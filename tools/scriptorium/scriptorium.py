#!/usr/bin/env python3
"""Converte livros PDF em Markdown com PyMuPDF4LLM, extraindo imagens.

Ferramenta independente do JysNexus. Não usa rede, não baixa modelos,
fontes ou pacotes e nunca executa conteúdo do PDF.
"""

from __future__ import annotations

import argparse
import os
import re
import shutil
import sys
import tempfile
import uuid
from dataclasses import dataclass, field
from pathlib import Path
from typing import Any, Iterable, TextIO

# Evita o aviso informativo do PyMuPDF4LLM sobre o pacote opcional pymupdf_layout.
os.environ.setdefault("PYMUPDF_SUGGEST_LAYOUT_ANALYZER", "0")

_IMPORT_ERROR: Exception | None = None
try:
    import pymupdf

    import pymupdf4llm
    from pymupdf4llm.helpers.pymupdf_rag import IdentifyHeaders, TocHeaders

    pymupdf.TOOLS.mupdf_display_errors(False)
    pymupdf.TOOLS.mupdf_display_warnings(False)
except Exception as _exc:  # pragma: no cover - depende do ambiente de instalação
    pymupdf = None  # type: ignore[assignment]
    pymupdf4llm = None  # type: ignore[assignment]
    IdentifyHeaders = None  # type: ignore[assignment]
    TocHeaders = None  # type: ignore[assignment]
    _IMPORT_ERROR = _exc

VERSION = "0.1.0"
PROG = "Scriptorium"

EXIT_OK = 0
EXIT_ERROR = 1
EXIT_USAGE = 2
EXIT_OVERWRITE = 3

MIN_USEFUL_ALNUM_CHARS = 20
SCANNED_VISUAL_COVERAGE = 0.35
IMAGE_SIZE_LIMIT = 0.02
OCR_DPI = 300
DEFAULT_OCR_LANGUAGE = "por+eng"
DEFAULT_CHUNK_PAGES = 10
IMAGE_FORMAT = "png"

OCR_ENABLE_HINT = (
    "Para habilitar o OCR offline, instale localmente o Tesseract OCR e os dados de "
    "idioma (por exemplo, por.traineddata e eng.traineddata), garanta que 'tesseract' "
    "esteja no PATH ou defina TESSDATA_PREFIX apontando para a pasta tessdata e rode "
    "novamente. Esta ferramenta não baixa nada durante a conversão."
)

_IMAGE_LINK_RE = re.compile(r"!\[[^\]]*\]\((?:<([^>]+)>|([^)\n]+))\)")


class ConversionError(Exception):
    """Erro de conversão de um arquivo, sem interromper o lote."""


class OutputConflictError(ConversionError):
    """A saída já existe e a sobrescrita não foi autorizada."""


class DialogUnavailableError(Exception):
    """Não foi possível abrir o diálogo gráfico de seleção de arquivos."""


class ChapterSplitError(Exception):
    """Não foi possível separar um Markdown pelos capítulos do sumário."""


@dataclass
class OcrSetup:
    available: bool
    tessdata: str | None = None
    languages: str = ""
    requested: str = DEFAULT_OCR_LANGUAGE
    reason: str | None = None
    notes: list[str] = field(default_factory=list)


@dataclass
class ConversionOptions:
    overwrite: bool = False
    recursive: bool = False
    ocr_enabled: bool = True
    ocr_language: str = DEFAULT_OCR_LANGUAGE
    chunk_pages: int = DEFAULT_CHUNK_PAGES


@dataclass
class FileResult:
    input_path: str
    markdown_path: str | None = None
    images_dir: str | None = None
    page_count: int = 0
    image_count: int = 0
    ocr_pages: list[int] = field(default_factory=list)
    pages_without_ocr: list[int] = field(default_factory=list)
    empty_pages: list[int] = field(default_factory=list)
    warnings: list[str] = field(default_factory=list)
    error: str | None = None
    status: str = "ok"  # ok | conflict | error


# ---------------------------------------------------------------------------
# Dependências, OCR local e utilidades de texto
# ---------------------------------------------------------------------------


def _require_dependencies() -> None:
    if _IMPORT_ERROR is not None:
        raise ConversionError(
            "Dependências Python ausentes (PyMuPDF4LLM/PyMuPDF). Execute uma única vez: "
            "python -m pip install -r requirements.txt"
        )


def _split_languages(value: str) -> list[str]:
    tokens: list[str] = []
    for raw in re.split(r"[+,]", value or ""):
        token = raw.strip()
        if token and token not in tokens:
            tokens.append(token)
    return tokens


def _valid_language_token(token: str) -> bool:
    return bool(re.fullmatch(r"[A-Za-z0-9_]+", token))


def _tessdata_languages(folder: Path) -> list[str]:
    try:
        return sorted(
            entry.name[: -len(".traineddata")]
            for entry in folder.iterdir()
            if entry.is_file() and entry.name.lower().endswith(".traineddata")
        )
    except OSError:
        return []


def _system_tessdata_dirs() -> list[Path]:
    """Locais comuns de tessdata, sem executar shell nem acessar a rede."""
    dirs: list[Path] = []
    for env_name, default in (
        ("ProgramFiles", r"C:\Program Files"),
        ("ProgramFiles(x86)", r"C:\Program Files (x86)"),
    ):
        base = os.environ.get(env_name) or default
        dirs.append(Path(base) / "Tesseract-OCR" / "tessdata")
    import glob

    for pattern in (
        "/usr/share/tesseract-ocr/*/tessdata",
        "/usr/share/tessdata",
        "/usr/local/share/tessdata",
        "/opt/homebrew/share/tessdata",
        "/usr/local/share/tesseract-ocr/*/tessdata",
    ):
        for match in glob.glob(pattern):
            dirs.append(Path(match))
    return dirs


def _tessdata_candidates(env: dict[str, str], find_executable: Any) -> list[Path]:
    candidates: list[Path] = []

    def add(path: Path) -> None:
        try:
            resolved = path.expanduser()
        except Exception:
            resolved = path
        if resolved not in candidates:
            candidates.append(resolved)

    prefix = (env.get("TESSDATA_PREFIX") or "").strip()
    if prefix:
        prefix_path = Path(prefix)
        add(prefix_path)
        add(prefix_path / "tessdata")

    exe = find_executable("tesseract")
    if exe:
        exe_path = Path(exe)
        parent = exe_path.parent
        add(parent / "tessdata")
        add(parent.parent / "share" / "tessdata")
        add(parent.parent / "share" / "tesseract-ocr" / "tessdata")
        add(parent.parent.parent / "share" / "tessdata")

    for path in _system_tessdata_dirs():
        add(path)
    return candidates


def detect_ocr(
    language: str = DEFAULT_OCR_LANGUAGE,
    enabled: bool = True,
    *,
    env: dict[str, str] | None = None,
    find_executable: Any = None,
) -> OcrSetup:
    """Detecta Tesseract/dados de idioma locais; nunca instala nem baixa nada."""
    requested_tokens = _split_languages(language)
    requested = "+".join(requested_tokens) or language
    if not enabled:
        return OcrSetup(
            available=False,
            requested=requested,
            reason="OCR automático desativado (--sem-ocr).",
        )
    if not requested_tokens:
        return OcrSetup(
            available=False,
            requested=requested,
            reason="Nenhum idioma de OCR foi informado (--idioma-ocr).",
        )
    invalid = [token for token in requested_tokens if not _valid_language_token(token)]
    if invalid:
        return OcrSetup(
            available=False,
            requested=requested,
            reason=(
                "Nome de idioma de OCR inválido: "
                + ", ".join(invalid)
                + ". Use códigos como por, eng (separados por +)."
            ),
        )

    env_map = os.environ if env is None else env
    finder = shutil.which if find_executable is None else find_executable
    candidates = _tessdata_candidates(env_map, finder)
    dirs_with_data = [
        (candidate, _tessdata_languages(candidate))
        for candidate in candidates
        if candidate.is_dir()
    ]
    dirs_with_data = [(path, langs) for path, langs in dirs_with_data if langs]

    if not dirs_with_data:
        return OcrSetup(
            available=False,
            requested=requested,
            reason=(
                "Tesseract OCR/dados de idioma não encontrados localmente "
                "(TESSDATA_PREFIX não definido e nenhuma pasta tessdata localizada)."
            ),
        )

    def score(item: tuple[Path, list[str]]) -> int:
        _, langs = item
        return sum(1 for token in requested_tokens if token in langs)

    best_dir, best_langs = max(dirs_with_data, key=score)
    selected = [token for token in requested_tokens if token in best_langs]
    if not selected:
        available_text = ", ".join(best_langs)
        missing_text = ", ".join(f"{token}.traineddata" for token in requested_tokens)
        return OcrSetup(
            available=False,
            requested=requested,
            reason=(
                f"Dados de idioma de OCR ausentes em {best_dir}: requer {missing_text}; "
                f"disponíveis: {available_text}."
            ),
        )

    missing = [token for token in requested_tokens if token not in selected]
    notes: list[str] = []
    if missing:
        notes.append(
            "Dados de idioma ausentes para "
            + ", ".join(missing)
            + f" em {best_dir}; OCR usando {'+'.join(selected)}."
        )
    return OcrSetup(
        available=True,
        tessdata=str(best_dir),
        languages="+".join(selected),
        requested=requested,
        notes=notes,
    )


def _ocr_page_text(page: Any, setup: OcrSetup) -> str:
    """Extrai texto de uma página usando o Tesseract local via PyMuPDF."""
    textpage = page.get_textpage_ocr(
        language=setup.languages,
        dpi=OCR_DPI,
        full=True,
        tessdata=setup.tessdata,
    )
    return textpage.extractTEXT() or ""


def _clean_inline(value: Any) -> str:
    if value is None:
        return ""
    text = str(value).replace("\x00", " ")
    text = re.sub(r"\s+", " ", text).strip()
    return text


def _escape_md_text(value: str) -> str:
    text = _clean_inline(value)
    return re.sub(r"([\\`*_{}\[\]<>])", r"\\\1", text)


def _format_page_ranges(pages: Iterable[int]) -> str:
    ordered = sorted(set(int(p) for p in pages))
    if not ordered:
        return ""
    parts: list[str] = []
    start = prev = ordered[0]
    for page in ordered[1:]:
        if page == prev + 1:
            prev = page
            continue
        parts.append(str(start) if start == prev else f"{start}-{prev}")
        start = prev = page
    parts.append(str(start) if start == prev else f"{start}-{prev}")
    return ", ".join(parts)


def _format_ocr_markdown(text: str) -> str:
    text = (text or "").replace("\r\n", "\n").replace("\r", "\n")
    text = text.replace("\x00", "")
    text = "".join(
        ch for ch in text if ch in "\n\t" or ord(ch) >= 32
    )
    lines = [line.rstrip() for line in text.splitlines()]
    while lines and not lines[0].strip():
        lines.pop(0)
    while lines and not lines[-1].strip():
        lines.pop()
    return "\n".join(lines)


def _useful_alnum_count(text: str) -> int:
    return sum(1 for ch in (text or "") if ch.isalnum())


# ---------------------------------------------------------------------------
# Classificação de páginas
# ---------------------------------------------------------------------------


@dataclass
class PageInfo:
    kind: str  # text | empty | needs_ocr
    useful_chars: int
    has_visual: bool
    image_coverage: float


def _page_visual_metrics(page: Any) -> tuple[bool, float]:
    page_area = abs(page.rect)
    if page_area <= 0:
        page_area = 1.0
    max_coverage = 0.0
    has_visual = False
    try:
        image_infos = page.get_image_info()
    except Exception:
        image_infos = []
    for info in image_infos:
        try:
            rect = pymupdf.Rect(info.get("bbox")) & page.rect
        except Exception:
            continue
        if rect.is_empty or rect.width <= 1 or rect.height <= 1:
            continue
        has_visual = True
        max_coverage = max(max_coverage, abs(rect) / page_area)
    if not has_visual:
        try:
            for item in page.get_bboxlog():
                kind = item[0] if item else ""
                if "path" in kind:
                    has_visual = True
                    break
        except Exception:
            try:
                has_visual = bool(page.get_drawings())
            except Exception:
                has_visual = False
    return has_visual, min(max_coverage, 1.0)


def classify_page(page: Any) -> PageInfo:
    try:
        text = page.get_text("text") or ""
    except Exception:
        text = ""
    useful_chars = _useful_alnum_count(text)
    has_visual, coverage = _page_visual_metrics(page)

    if not text.strip() and not has_visual:
        return PageInfo("empty", 0, False, coverage)
    if useful_chars >= MIN_USEFUL_ALNUM_CHARS:
        return PageInfo("text", useful_chars, has_visual, coverage)
    if useful_chars > 0:
        if has_visual and coverage >= SCANNED_VISUAL_COVERAGE:
            return PageInfo("needs_ocr", useful_chars, has_visual, coverage)
        return PageInfo("text", useful_chars, has_visual, coverage)
    if has_visual:
        return PageInfo("needs_ocr", useful_chars, has_visual, coverage)
    if text.strip():
        return PageInfo("text", useful_chars, has_visual, coverage)
    return PageInfo("empty", 0, False, coverage)


# ---------------------------------------------------------------------------
# Cabeçalhos via TOC + tamanhos de fonte do PyMuPDF4LLM
# ---------------------------------------------------------------------------


class _HeaderDetector:
    def __init__(self, toc_headers: Any = None, identify_headers: Any = None) -> None:
        self._toc = toc_headers
        self._identify = identify_headers

    def __call__(self, span: dict, page: Any = None) -> str:
        if self._toc is not None:
            try:
                header = self._toc.get_header_id(span, page=page)
                if header:
                    return header
            except Exception:
                pass
        if self._identify is not None:
            try:
                return self._identify.get_header_id(span, page=page)
            except Exception:
                return ""
        return ""


def _build_header_detector(doc: Any, toc: list) -> Any:
    toc_headers = None
    if toc and TocHeaders is not None:
        try:
            toc_headers = TocHeaders(doc)
        except Exception:
            toc_headers = None
    identify_headers = None
    if IdentifyHeaders is not None:
        try:
            identify_headers = IdentifyHeaders(doc)
        except Exception:
            identify_headers = None
    if toc_headers is None and identify_headers is None:
        return False
    return _HeaderDetector(toc_headers, identify_headers)


# ---------------------------------------------------------------------------
# Markdown: cabeçalho, TOC, páginas e imagens
# ---------------------------------------------------------------------------


def _normalize_toc(raw_toc: Any) -> list[tuple[int, str, int]]:
    entries: list[tuple[int, str, int]] = []
    if not isinstance(raw_toc, (list, tuple)):
        return entries
    for item in raw_toc:
        if not isinstance(item, (list, tuple)) or len(item) < 3:
            continue
        try:
            level = max(1, int(item[0]))
        except Exception:
            level = 1
        title = _clean_inline(item[1])
        try:
            page = int(item[2])
        except Exception:
            page = 0
        if title:
            entries.append((min(level, 6), title, page))
    return entries


def _build_markdown_header(
    pdf_path: Path,
    metadata: dict[str, Any],
    toc: list[tuple[int, str, int]],
    page_count: int,
) -> str:
    title = _clean_inline(metadata.get("title")) or pdf_path.stem
    lines: list[str] = [f"# {_escape_md_text(title)}", ""]
    lines.append(f"- **Arquivo:** {_escape_md_text(pdf_path.name)}")
    lines.append(f"- **Páginas:** {page_count}")
    for label, key in (
        ("Autor", "author"),
        ("Assunto", "subject"),
        ("Palavras-chave", "keywords"),
        ("Criador", "creator"),
        ("Produtor", "producer"),
        ("Criado em", "creationDate"),
        ("Modificado em", "modDate"),
    ):
        value = _clean_inline(metadata.get(key))
        if value:
            lines.append(f"- **{label}:** {_escape_md_text(value)}")
    lines.append("")

    if toc:
        lines.append("## Sumário")
        lines.append("")
        for level, entry_title, page in toc:
            indent = "  " * (level - 1)
            suffix = f" — página {page}" if page > 0 else ""
            lines.append(f"{indent}- {_escape_md_text(entry_title)}{suffix}")
        lines.append("")
    return "\n".join(lines) + "\n"


def _output_dir_for(pdf_path: Path) -> Path:
    return pdf_path.parent / pdf_path.stem


def _image_folder_for(pdf_path: Path) -> Path:
    return _output_dir_for(pdf_path) / f"{pdf_path.stem}_images"


def _markdown_path_for(pdf_path: Path) -> Path:
    return _output_dir_for(pdf_path) / f"{pdf_path.stem}.md"


_PAGE_MARKER_RE = re.compile(r"^<!-- Página (\d+) de (\d+) -->\s*$", re.MULTILINE)
_TOC_ENTRY_RE = re.compile(r"^(?P<indent> *)- (?P<title>.+?) — página (?P<page>\d+)\s*$")


def split_markdown_chapters(markdown_path: Path, *, overwrite: bool = False) -> Path:
    """Separa um Markdown convertido em arquivos pelos capítulos do sumário.

    Usa apenas o sumário gerado pela ferramenta e os marcadores de página, de
    modo que títulos repetidos no corpo não causem cortes incorretos.
    """
    markdown_path = Path(markdown_path)
    if not markdown_path.is_file():
        raise ChapterSplitError(f"Markdown não encontrado: {markdown_path}")
    if markdown_path.suffix.lower() != ".md":
        raise ChapterSplitError(f"A entrada precisa ter extensão .md: {markdown_path}")
    try:
        content = markdown_path.read_text(encoding="utf-8")
    except OSError as exc:
        raise ChapterSplitError(f"Não foi possível ler o Markdown: {exc}") from exc

    toc_start = re.search(r"^## Sumário\s*$", content, re.MULTILINE)
    if not toc_start:
        raise ChapterSplitError("O Markdown não contém um sumário reconhecível (## Sumário).")
    toc_end = re.search(r"^<!-- Página \d+ de \d+ -->\s*$", content[toc_start.end():], re.MULTILINE)
    toc_text = content[toc_start.end(): toc_start.end() + toc_end.start()] if toc_end else content[toc_start.end():]
    chapters: list[tuple[str, int]] = []
    for line in toc_text.splitlines():
        match = _TOC_ENTRY_RE.match(line)
        if match and len(match.group("indent")) == 0:
            title = re.sub(r"[\\`*_{}\[\]<>]", "", match.group("title")).strip()
            if title and not title.lower() in {item[0].lower() for item in chapters}:
                chapters.append((title, int(match.group("page"))))
    if not chapters:
        raise ChapterSplitError("O sumário não contém capítulos de nível 1 com páginas.")

    markers = list(_PAGE_MARKER_RE.finditer(content))
    marker_by_page = {int(match.group(1)): match for match in markers}
    missing = [page for _, page in chapters if page not in marker_by_page]
    if missing:
        raise ChapterSplitError("Não encontrei marcadores para as páginas do sumário: " + ", ".join(map(str, missing)))
    chapters.sort(key=lambda item: item[1])
    if any(chapters[index][1] == chapters[index - 1][1] for index in range(1, len(chapters))):
        raise ChapterSplitError("O sumário contém capítulos diferentes iniciando na mesma página.")

    output_dir = markdown_path.parent / f"{markdown_path.stem}_capitulos"
    if output_dir.exists() and not overwrite:
        raise ChapterSplitError(f"A pasta de capítulos já existe: {output_dir}. Use --sobrescrever.")
    output_dir.mkdir(parents=True, exist_ok=True)
    used_names: set[str] = set()
    for index, (title, page) in enumerate(chapters, start=1):
        start = marker_by_page[page].start()
        end = marker_by_page[chapters[index][1]].start() if index < len(chapters) else len(content)
        body = content[start:end].strip() + "\n"
        safe = re.sub(r"[^0-9A-Za-zÀ-ÿ]+", "-", title).strip("-").lower() or f"capitulo-{index:02d}"
        filename = f"{index:02d}-{safe}.md"
        if filename in used_names:
            filename = f"{index:02d}-capitulo.md"
        used_names.add(filename)
        (output_dir / filename).write_text(f"# {title}\n\n{body}", encoding="utf-8")
    return output_dir


def _rewrite_markdown_images(
    page_text: str,
    *,
    page_number: int,
    raw_images_dir: Path,
    staged_images_dir: Path,
    images_folder_name: str,
    source_to_name: dict[str, tuple[str, str]],
    image_counter: list[int],
    page_sequences: dict[int, int],
) -> str:
    raw_root = raw_images_dir.resolve()

    def replace(match: re.Match[str]) -> str:
        raw_dest = match.group(1) or match.group(2) or ""
        dest = raw_dest.strip()
        if dest.startswith("<") and dest.endswith(">"):
            dest = dest[1:-1]
        try:
            source_path = Path(dest)
            if not source_path.is_absolute():
                source_path = (raw_images_dir / source_path).resolve()
            else:
                source_path = source_path.resolve()
            relative = source_path.relative_to(raw_root)
        except (ValueError, OSError):
            return match.group(0)
        if len(relative.parts) != 1 or not source_path.is_file():
            return match.group(0)
        source_name = relative.name
        if source_name in source_to_name:
            relative_ref, alt = source_to_name[source_name]
            return f"![{alt}](<{relative_ref}>)"

        page_sequences[page_number] = page_sequences.get(page_number, 0) + 1
        sequence = page_sequences[page_number]
        image_counter[0] += 1
        new_name = f"pagina-{page_number:03d}-imagem-{sequence:02d}.{IMAGE_FORMAT}"
        staged_images_dir.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(source_path, staged_images_dir / new_name)
        relative_ref = f"{images_folder_name}/{new_name}"
        alt = f"Imagem {sequence} da página {page_number}"
        source_to_name[source_name] = (relative_ref, alt)
        return f"![{alt}](<{relative_ref}>)"

    return _IMAGE_LINK_RE.sub(replace, page_text or "")


def _extract_image_links(markdown: str) -> list[str]:
    links: list[str] = []
    for match in _IMAGE_LINK_RE.finditer(markdown or ""):
        raw_dest = match.group(1) or match.group(2) or ""
        if raw_dest:
            links.append(match.group(0))
    return links


def _normalize_for_compare(text: str) -> str:
    text = _IMAGE_LINK_RE.sub(" ", text or "")
    text = re.sub(r"[*_`~\\#>\[\]()|]", " ", text)
    return re.sub(r"\s+", " ", text).strip().casefold()


def _extract_digital_text_over_images(page: Any) -> list[str]:
    """Extrai texto digital desenhado dentro de áreas de imagem.

    O PyMuPDF4LLM legado ignora linhas de texto cujo retângulo cai dentro de
    imagens, mesmo com force_text=True. Este extrator garante que esse texto
    não seja perdido; a comparação com o Markdown evita duplicações.
    """
    try:
        image_infos = page.get_image_info()
    except Exception:
        return []
    image_rects: list[Any] = []
    for info in image_infos:
        try:
            rect = pymupdf.Rect(info.get("bbox")) & page.rect
        except Exception:
            continue
        if not rect.is_empty and abs(rect) > 0:
            image_rects.append(rect)
    if not image_rects:
        return []
    try:
        data = page.get_text("dict")
    except Exception:
        return []
    blocks: list[str] = []
    for block in data.get("blocks", []):
        if block.get("type") != 0:
            continue
        lines: list[str] = []
        for line in block.get("lines", []):
            try:
                line_rect = pymupdf.Rect(line.get("bbox"))
            except Exception:
                continue
            line_area = abs(line_rect)
            if line_area <= 0:
                continue
            inside = False
            for image_rect in image_rects:
                intersection = line_rect & image_rect
                if not intersection.is_empty and abs(intersection) >= 0.5 * line_area:
                    inside = True
                    break
            if not inside:
                continue
            line_text = _clean_inline(
                "".join(str(span.get("text", "")) for span in line.get("spans", []))
            )
            if line_text:
                lines.append(line_text)
        if lines:
            blocks.append(" ".join(lines))
    return blocks


def _append_missing_overlay_text(body: str, existing_markdown: str, page: Any) -> str:
    existing_normalized = _normalize_for_compare(existing_markdown)
    extras: list[str] = []
    for block in _extract_digital_text_over_images(page):
        normalized = _normalize_for_compare(block)
        if normalized and normalized not in existing_normalized:
            extras.append(block)
    if not extras:
        return body
    suffix = "\n\n".join(extras)
    if body.strip():
        return body.rstrip() + "\n\n" + suffix
    return suffix


def _warning_block(page_number: int, message: str) -> str:
    return f"> **Aviso (página {page_number}):** {message}"


def _write_page(
    handle: TextIO,
    page_number: int,
    page_count: int,
    body: str,
) -> None:
    handle.write("\n\n---\n\n")
    handle.write(f"<!-- Página {page_number} de {page_count} -->\n\n")
    cleaned = (body or "").strip("\n")
    if cleaned.strip():
        handle.write(cleaned.rstrip() + "\n")
    else:
        handle.write("*Página sem conteúdo extraído.*\n")


# ---------------------------------------------------------------------------
# Commit seguro da saída (proteção contra sobrescrita e rollback)
# ---------------------------------------------------------------------------


def _validate_existing_targets(md_path: Path, images_dir: Path) -> None:
    output_dir = md_path.parent
    if output_dir.exists() and not output_dir.is_dir():
        raise ConversionError(
            f"O diretório de saída {output_dir} existe como arquivo e não pode ser "
            "substituído automaticamente. Remova-o manualmente."
        )
    if md_path.exists() and md_path.is_dir():
        raise ConversionError(
            f"A saída Markdown {md_path} existe como diretório e não pode ser "
            "substituída automaticamente. Remova-a manualmente."
        )
    if images_dir.exists() and not images_dir.is_dir():
        raise ConversionError(
            f"O caminho de imagens {images_dir} existe como arquivo e não pode ser "
            "substituído automaticamente. Remova-o manualmente."
        )


def _conflict_message(md_path: Path, images_dir: Path) -> str:
    existing = [str(path.resolve()) for path in (md_path, images_dir) if path.exists()]
    listed = ", ".join(existing) if existing else str(md_path.resolve())
    return (
        f"Saída existente: {listed}. Nada foi alterado; use --sobrescrever para "
        "substituir explicitamente."
    )


def _remove_file_quietly(path: Path) -> None:
    try:
        if path.exists() or path.is_symlink():
            path.unlink()
    except OSError:
        pass


def _remove_dir_quietly(path: Path) -> None:
    try:
        if path.exists():
            shutil.rmtree(path, ignore_errors=True)
    except OSError:
        pass


def _commit_outputs(
    md_path: Path,
    images_dir: Path,
    staged_md: Path,
    staged_images_dir: Path | None,
    overwrite: bool,
) -> None:
    parent = md_path.parent
    _validate_existing_targets(md_path, images_dir)
    if not overwrite and (md_path.exists() or images_dir.exists()):
        raise OutputConflictError(_conflict_message(md_path, images_dir))

    parent_existed = parent.exists()
    parent.mkdir(parents=True, exist_ok=True)

    token = uuid.uuid4().hex[:12]
    tmp_md = parent / f".{md_path.name}.tmp-{token}"
    tmp_img = parent / f".{images_dir.name}.tmp-{token}"
    bak_md = parent / f".{md_path.name}.bak-{token}"
    bak_img = parent / f".{images_dir.name}.bak-{token}"

    md_backed_up = False
    img_backed_up = False
    md_placed = False
    img_placed = False
    has_images = (
        staged_images_dir is not None
        and staged_images_dir.is_dir()
        and any(staged_images_dir.iterdir())
    )

    try:
        shutil.copyfile(staged_md, tmp_md)
        if has_images:
            shutil.copytree(staged_images_dir, tmp_img)

        if overwrite:
            if md_path.exists():
                os.replace(md_path, bak_md)
                md_backed_up = True
            if images_dir.exists():
                os.replace(images_dir, bak_img)
                img_backed_up = True
        elif md_path.exists() or images_dir.exists():
            raise OutputConflictError(_conflict_message(md_path, images_dir))

        os.replace(tmp_md, md_path)
        md_placed = True
        if has_images:
            os.replace(tmp_img, images_dir)
            img_placed = True
    except Exception:
        try:
            if img_placed and images_dir.exists():
                _remove_dir_quietly(images_dir)
            if img_backed_up and bak_img.exists() and not images_dir.exists():
                os.replace(bak_img, images_dir)
            if md_placed and md_path.exists():
                _remove_file_quietly(md_path)
            if md_backed_up and bak_md.exists() and not md_path.exists():
                os.replace(bak_md, md_path)
        except Exception:
            pass
        _remove_file_quietly(tmp_md)
        _remove_dir_quietly(tmp_img)
        if not parent_existed:
            try:
                parent.rmdir()
            except OSError:
                pass
        raise
    else:
        if md_backed_up:
            _remove_file_quietly(bak_md)
        if img_backed_up:
            _remove_dir_quietly(bak_img)
    finally:
        _remove_file_quietly(tmp_md)
        _remove_dir_quietly(tmp_img)


# ---------------------------------------------------------------------------
# Conversão de um PDF
# ---------------------------------------------------------------------------


def _open_pdf(pdf_path: Path) -> Any:
    if not pdf_path.exists():
        raise ConversionError(f"Arquivo não encontrado: {pdf_path}")
    if not pdf_path.is_file():
        raise ConversionError(f"O caminho não é um arquivo PDF: {pdf_path}")
    try:
        doc = pymupdf.open(str(pdf_path))
    except PermissionError as exc:
        raise ConversionError(
            f"Sem permissão para ler o arquivo {pdf_path}: {exc}"
        ) from exc
    except Exception as exc:
        raise ConversionError(
            f"PDF inválido, corrompido ou inacessível ({pdf_path}): {exc}"
        ) from exc
    if not getattr(doc, "is_pdf", False):
        try:
            doc.close()
        except Exception:
            pass
        raise ConversionError(
            f"O arquivo não é um PDF válido: {pdf_path}"
        )
    if getattr(doc, "needs_pass", False):
        try:
            doc.close()
        except Exception:
            pass
        raise ConversionError(
            f"PDF criptografado/protegido por senha ({pdf_path}); não é possível "
            "converter sem a senha."
        )
    return doc


def _convert_chunk(
    doc: Any,
    page_indices: list[int],
    *,
    header_detector: Any,
    raw_images_dir: Path,
    warnings: list[str],
) -> list[dict[str, Any]]:
    """Converte um bloco de páginas com PyMuPDF4LLM; isola falhas por página."""
    kwargs = dict(
        pages=list(page_indices),
        page_chunks=True,
        write_images=True,
        embed_images=False,
        ignore_images=False,
        ignore_graphics=False,
        force_text=True,
        image_size_limit=IMAGE_SIZE_LIMIT,
        image_path=str(raw_images_dir),
        image_format=IMAGE_FORMAT,
        filename="figura",
        hdr_info=header_detector,
        show_progress=False,
    )
    if hasattr(pymupdf4llm, "parse_document"):
        # Em versões com o pipeline de layout, o OCR do próprio pacote pode
        # tentar baixar modelos; o OCR aqui é feito apenas com Tesseract local.
        kwargs["use_ocr"] = False
    try:
        chunks = pymupdf4llm.to_markdown(doc, **kwargs)
        if not isinstance(chunks, list) or len(chunks) != len(page_indices):
            raise RuntimeError("retorno inesperado do PyMuPDF4LLM")
        return chunks
    except Exception as chunk_exc:
        if len(page_indices) == 1:
            return [_fallback_page_chunk(doc, page_indices[0], chunk_exc, warnings)]
        chunks: list[dict[str, Any]] = []
        for page_index in page_indices:
            try:
                single = pymupdf4llm.to_markdown(doc, **{**kwargs, "pages": [page_index]})
                if not isinstance(single, list) or len(single) != 1:
                    raise RuntimeError("retorno inesperado do PyMuPDF4LLM")
                chunks.append(single[0])
            except Exception as page_exc:
                chunks.append(
                    _fallback_page_chunk(doc, page_index, page_exc, warnings)
                )
        return chunks


def _fallback_page_chunk(
    doc: Any,
    page_index: int,
    exc: Exception,
    warnings: list[str],
) -> dict[str, Any]:
    page_number = page_index + 1
    message = (
        f"Página {page_number}: falha ao extrair layout com PyMuPDF4LLM "
        f"({type(exc).__name__}: {exc}); usado texto simples como fallback."
    )
    warnings.append(message)
    try:
        text = doc[page_index].get_text("text") or ""
    except Exception:
        text = ""
    if text.strip():
        text = _warning_block(page_number, "layout extraído em modo de fallback.") + "\n\n" + text
    else:
        text = _warning_block(page_number, "layout extraído em modo de fallback, sem texto.")
    return {"text": text, "metadata": {"page": page_number}, "images": []}


def convert_pdf(
    pdf_path: Path | str,
    options: ConversionOptions | None = None,
    ocr_setup: OcrSetup | None = None,
) -> FileResult:
    """Converte um PDF e retorna um resultado detalhado; nunca derruba o lote."""
    opts = options or ConversionOptions()
    pdf = Path(pdf_path).expanduser()
    try:
        pdf = pdf.resolve()
    except OSError:
        pass
    md_path = _markdown_path_for(pdf)
    images_dir = _image_folder_for(pdf)
    result = FileResult(
        input_path=str(pdf),
        markdown_path=str(md_path),
        images_dir=None,
    )
    try:
        _require_dependencies()
        _validate_existing_targets(md_path, images_dir)
        if not opts.overwrite and (md_path.exists() or images_dir.exists()):
            result.status = "conflict"
            result.error = _conflict_message(md_path, images_dir)
            result.images_dir = str(images_dir) if images_dir.exists() else None
            return result
        if opts.chunk_pages < 1:
            raise ConversionError("--paginas-por-bloco deve ser um inteiro maior ou igual a 1.")
        if ocr_setup is None:
            ocr_setup = detect_ocr(opts.ocr_language, enabled=opts.ocr_enabled)

        doc = _open_pdf(pdf)
        try:
            try:
                metadata = doc.metadata or {}
            except Exception:
                metadata = {}
            try:
                toc = _normalize_toc(doc.get_toc(simple=True))
            except Exception:
                toc = []
            page_count = int(doc.page_count)
            result.page_count = page_count
            warnings: list[str] = []
            ocr_pages: list[int] = []
            pages_without_ocr: list[int] = []
            no_ocr_reasons: dict[int, str] = {}
            empty_pages: list[int] = []
            image_counter = [0]
            source_to_name: dict[str, tuple[str, str]] = {}
            page_sequences: dict[int, int] = {}

            with tempfile.TemporaryDirectory(prefix="jys-pdf-to-md-") as temp_root_str:
                temp_root = Path(temp_root_str)
                raw_images_dir = temp_root / "raw_images"
                raw_images_dir.mkdir(parents=True, exist_ok=True)
                staged_images_dir = temp_root / "images"
                staged_md = temp_root / "output.md"

                header_detector = (
                    _build_header_detector(doc, toc) if page_count else False
                )

                with staged_md.open("w", encoding="utf-8", newline="\n") as handle:
                    handle.write(
                        _build_markdown_header(pdf, metadata, toc, page_count)
                    )
                    if page_count == 0:
                        warnings.append(
                            "PDF sem páginas; apenas o cabeçalho foi gerado."
                        )
                        handle.write("\n> *PDF sem páginas.*\n")

                    chunk_size = max(1, int(opts.chunk_pages))
                    for chunk_start in range(0, page_count, chunk_size):
                        chunk_indices = list(
                            range(
                                chunk_start,
                                min(chunk_start + chunk_size, page_count),
                            )
                        )
                        page_infos: dict[int, PageInfo] = {}
                        for page_index in chunk_indices:
                            try:
                                page_infos[page_index] = classify_page(doc[page_index])
                            except Exception:
                                page_infos[page_index] = PageInfo(
                                    "text", 0, False, 0.0
                                )

                        chunks = _convert_chunk(
                            doc,
                            chunk_indices,
                            header_detector=header_detector,
                            raw_images_dir=raw_images_dir,
                            warnings=warnings,
                        )

                        for page_index, chunk in zip(chunk_indices, chunks):
                            page_number = page_index + 1
                            page_info = page_infos[page_index]
                            page_text = (
                                str(chunk.get("text") or "")
                                if isinstance(chunk, dict)
                                else ""
                            )
                            rewritten = _rewrite_markdown_images(
                                page_text,
                                page_number=page_number,
                                raw_images_dir=raw_images_dir,
                                staged_images_dir=staged_images_dir,
                                images_folder_name=images_dir.name,
                                source_to_name=source_to_name,
                                image_counter=image_counter,
                                page_sequences=page_sequences,
                            )
                            body: str

                            if page_info.kind == "empty":
                                empty_pages.append(page_number)
                                body = "> *Página vazia (sem texto nem imagens).*"
                                if rewritten.strip():
                                    body += "\n\n" + rewritten.strip()
                            elif page_info.kind == "needs_ocr":
                                if ocr_setup and ocr_setup.available:
                                    try:
                                        ocr_text = _ocr_page_text(
                                            doc[page_index], ocr_setup
                                        )
                                    except Exception as ocr_exc:
                                        reason = (
                                            f"falha no OCR local ({type(ocr_exc).__name__}: "
                                            f"{ocr_exc}). {OCR_ENABLE_HINT}"
                                        )
                                        pages_without_ocr.append(page_number)
                                        no_ocr_reasons[page_number] = reason
                                        body = _warning_block(
                                            page_number,
                                            "sem texto extraível; OCR não pôde ser aplicado. "
                                            + reason,
                                        )
                                        if rewritten.strip():
                                            body += "\n\n" + rewritten.strip()
                                    else:
                                        ocr_md = _format_ocr_markdown(ocr_text)
                                        if _useful_alnum_count(ocr_md) > 0:
                                            ocr_pages.append(page_number)
                                            body = (
                                                f"<!-- OCR aplicado na página {page_number} "
                                                f"(idioma: {ocr_setup.languages}) -->\n\n"
                                                + ocr_md
                                            )
                                            image_links = _extract_image_links(rewritten)
                                            if image_links:
                                                body += "\n\n" + "\n\n".join(image_links)
                                        else:
                                            reason = (
                                                "OCR não reconheceu texto útil. "
                                                + OCR_ENABLE_HINT
                                            )
                                            pages_without_ocr.append(page_number)
                                            no_ocr_reasons[page_number] = reason
                                            body = _warning_block(
                                                page_number,
                                                "sem texto extraível; "
                                                + reason,
                                            )
                                            if rewritten.strip():
                                                body += "\n\n" + rewritten.strip()
                                else:
                                    base_reason = (
                                        ocr_setup.reason
                                        if ocr_setup and ocr_setup.reason
                                        else "motor de OCR local indisponível."
                                    )
                                    reason = f"{base_reason} {OCR_ENABLE_HINT}"
                                    pages_without_ocr.append(page_number)
                                    no_ocr_reasons[page_number] = reason
                                    body = _warning_block(
                                        page_number,
                                        "sem texto extraível; OCR não aplicado. "
                                        + reason,
                                    )
                                    if rewritten.strip():
                                        body += "\n\n" + rewritten.strip()
                            else:
                                body = rewritten

                            body = _append_missing_overlay_text(
                                body, body, doc[page_index]
                            )
                            _write_page(handle, page_number, page_count, body)

                        del chunks

                result.image_count = image_counter[0]
                result.images_dir = (
                    str(images_dir) if image_counter[0] > 0 else None
                )
                result.ocr_pages = sorted(ocr_pages)
                result.pages_without_ocr = sorted(pages_without_ocr)
                result.empty_pages = sorted(empty_pages)

                if empty_pages:
                    warnings.append(
                        "Páginas vazias (sem texto nem imagens): "
                        + _format_page_ranges(empty_pages)
                        + "."
                    )
                if pages_without_ocr:
                    ranges = _format_page_ranges(pages_without_ocr)
                    unique_reasons = sorted(set(no_ocr_reasons.values()))
                    if len(unique_reasons) == 1:
                        detail = unique_reasons[0]
                    else:
                        detail = "; ".join(
                            f"página {page}: {no_ocr_reasons.get(page, 'motivo desconhecido')}"
                            for page in sorted(pages_without_ocr)
                        )
                    warnings.append(f"Páginas sem OCR: {ranges}. {detail}")
                if ocr_pages and ocr_setup and ocr_setup.notes:
                    warnings.extend(ocr_setup.notes)
                result.warnings = warnings

                try:
                    doc.close()
                except Exception:
                    pass
                doc = None
                _commit_outputs(
                    md_path,
                    images_dir,
                    staged_md,
                    staged_images_dir if image_counter[0] > 0 else None,
                    opts.overwrite,
                )
            result.status = "ok"
            result.error = None
            return result
        finally:
            if doc is not None:
                try:
                    doc.close()
                except Exception:
                    pass
    except OutputConflictError as exc:
        result.status = "conflict"
        result.error = str(exc)
        result.images_dir = str(images_dir) if images_dir.exists() else None
        return result
    except PermissionError as exc:
        result.status = "error"
        result.error = (
            f"Sem permissão para gravar a saída em {pdf.parent}: {exc}. "
            "Nada foi sobrescrito."
        )
        return result
    except ConversionError as exc:
        result.status = "error"
        result.error = str(exc)
        return result
    except OSError as exc:
        result.status = "error"
        result.error = (
            f"Não foi possível gravar a saída em {pdf.parent}: {exc}. "
            "Nada foi sobrescrito."
        )
        return result
    except Exception as exc:
        result.status = "error"
        result.error = (
            f"Falha inesperada ao converter {pdf}: {type(exc).__name__}: {exc}"
        )
        return result


# ---------------------------------------------------------------------------
# Entradas, diálogo e CLI
# ---------------------------------------------------------------------------


def _norm_key(path: Path) -> str:
    try:
        resolved = path.resolve()
    except OSError:
        resolved = path.absolute()
    return os.path.normcase(str(resolved))


def _is_pdf_file(path: Path) -> bool:
    return path.suffix.lower() == ".pdf" and path.is_file()


def _scan_directory(directory: Path, recursive: bool) -> list[Path]:
    found: list[Path] = []
    try:
        if recursive:
            for root, dirnames, filenames in os.walk(directory, followlinks=False):
                dirnames.sort(key=str.casefold)
                for filename in filenames:
                    candidate = Path(root) / filename
                    if candidate.suffix.lower() == ".pdf":
                        try:
                            if candidate.is_file():
                                found.append(candidate)
                        except OSError:
                            continue
        else:
            with os.scandir(directory) as entries:
                for entry in entries:
                    try:
                        if entry.is_file() and entry.name.lower().endswith(".pdf"):
                            found.append(Path(entry.path))
                    except OSError:
                        continue
    except PermissionError as exc:
        raise ConversionError(
            f"Sem permissão para ler o diretório {directory}: {exc}"
        ) from exc
    except OSError as exc:
        raise ConversionError(
            f"Não foi possível ler o diretório {directory}: {exc}"
        ) from exc
    found.sort(key=lambda item: str(item).casefold())
    return found


def collect_inputs(
    entries: list[str],
    *,
    recursive: bool,
) -> tuple[list[Path], list[FileResult]]:
    """Expande arquivos/diretórios em PDFs únicos e registra erros de entrada."""
    pdfs: list[Path] = []
    errors: list[FileResult] = []
    seen: set[str] = set()

    for raw_entry in entries:
        entry_path = Path(raw_entry).expanduser()
        try:
            entry_abs = entry_path.resolve()
        except OSError:
            entry_abs = entry_path.absolute()
        if not entry_path.exists():
            errors.append(
                FileResult(
                    input_path=str(entry_abs),
                    status="error",
                    error=f"Caminho não encontrado: {raw_entry}",
                )
            )
            continue
        if entry_path.is_dir():
            try:
                candidates = _scan_directory(entry_path, recursive)
            except ConversionError as exc:
                errors.append(
                    FileResult(
                        input_path=str(entry_abs),
                        status="error",
                        error=str(exc),
                    )
                )
                continue
            if not candidates:
                errors.append(
                    FileResult(
                        input_path=str(entry_abs),
                        status="error",
                        error=(
                            "Nenhum arquivo PDF encontrado no diretório "
                            f"{entry_abs}"
                            + (" (busca recursiva)." if recursive else ".")
                        ),
                    )
                )
                continue
            for candidate in candidates:
                key = _norm_key(candidate)
                if key in seen:
                    continue
                seen.add(key)
                pdfs.append(candidate)
            continue
        if not entry_path.is_file():
            errors.append(
                FileResult(
                    input_path=str(entry_abs),
                    status="error",
                    error=f"O caminho não é um arquivo nem um diretório: {entry_abs}",
                )
            )
            continue
        if entry_path.suffix.lower() != ".pdf":
            errors.append(
                FileResult(
                    input_path=str(entry_abs),
                    status="error",
                    error=(
                        "O arquivo não tem extensão .pdf: "
                        f"{entry_abs}. Informe arquivos PDF ou diretórios."
                    ),
                )
            )
            continue
        key = _norm_key(entry_path)
        if key in seen:
            continue
        seen.add(key)
        pdfs.append(entry_path)
    return pdfs, errors


def select_pdfs_dialog() -> list[Path]:
    """Abre o diálogo padrão do sistema para escolher um ou mais PDFs."""
    root = None
    try:
        import tkinter as tk
        from tkinter import filedialog
    except Exception as exc:
        raise DialogUnavailableError(
            "tkinter não está disponível para abrir o diálogo gráfico"
        ) from exc
    try:
        root = tk.Tk()
        root.withdraw()
        try:
            root.attributes("-topmost", True)
        except Exception:
            pass
        selected = filedialog.askopenfilenames(
            parent=root,
            title="Selecione os arquivos PDF para converter em Markdown",
            filetypes=[
                ("Documentos PDF", "*.pdf *.PDF"),
                ("Todos os arquivos", "*.*"),
            ],
        )
    except Exception as exc:
        raise DialogUnavailableError(
            f"não foi possível abrir o diálogo gráfico ({exc})"
        ) from exc
    finally:
        if root is not None:
            try:
                root.destroy()
            except Exception:
                pass
    result: list[Path] = []
    for item in selected or ():
        text = str(item).strip()
        if text:
            result.append(Path(text))
    return result


class _PtBrArgumentParser(argparse.ArgumentParser):
    def format_usage(self) -> str:
        text = super().format_usage()
        return text.replace("usage:", "uso:", 1)

    def format_help(self) -> str:
        text = super().format_help()
        text = text.replace("usage:", "uso:", 1)
        text = text.replace("positional arguments:", "argumentos posicionais:")
        text = text.replace("options:", "opções:")
        return text

    def error(self, message: str) -> None:  # type: ignore[override]
        self.print_usage(sys.stderr)
        translated = self._translate_error(message)
        self.exit(EXIT_USAGE, f"{self.prog}: erro: {translated}\n")

    @staticmethod
    def _translate_error(message: str) -> str:
        patterns = (
            (r"^unrecognized arguments: (.+)$", r"argumentos não reconhecidos: \1"),
            (
                r"^the following arguments are required: (.+)$",
                r"argumentos obrigatórios ausentes: \1",
            ),
            (
                r"^argument ([^:]+): invalid choice: (.+) \(choose from (.+)\)$",
                r"argumento \1: escolha inválida: \2 (opções: \3)",
            ),
            (r"^argument ([^:]+): expected one argument$", r"argumento \1: esperava um valor"),
            (
                r"^argument ([^:]+): invalid int value: (.+)$",
                r"argumento \1: valor inteiro inválido: \2",
            ),
            (
                r"^argument ([^:]+): invalid positive_int value: (.+)$",
                r"argumento \1: valor inválido (inteiro positivo esperado): \2",
            ),
            (r"^argument ([^:]+): (.+)$", r"argumento \1: \2"),
        )
        for pattern, replacement in patterns:
            if re.match(pattern, message):
                return re.sub(pattern, replacement, message)
        return message


def _positive_int(value: str) -> int:
    try:
        number = int(value)
    except ValueError as exc:
        raise argparse.ArgumentTypeError(f"valor inteiro inválido: {value!r}") from exc
    if number < 1:
        raise argparse.ArgumentTypeError("deve ser maior ou igual a 1")
    return number


def build_parser() -> argparse.ArgumentParser:
    parser = _PtBrArgumentParser(
        prog=PROG,
        description=(
            "Converte livros PDF em Markdown usando PyMuPDF4LLM, reunindo o "
            "Markdown, imagens e capítulos em uma pasta <nome>/ ao lado de cada PDF. "
            "Sem argumentos, abre o diálogo local de seleção de PDFs quando disponível. "
            "A conversão é offline e nunca baixa modelos, fontes ou pacotes."
        ),
        epilog=(
            "Exemplos:\n"
            f"  python scriptorium.py livro.pdf\n"
            f"  python scriptorium.py \"Meu Livro.pdf\" outro.pdf\n"
            f"  python scriptorium.py --recursivo pasta_de_livros\n"
            f"  python scriptorium.py --sobrescrever livro.pdf\n"
            f"  python scriptorium.py --sem-ocr livro.pdf\n\n"
            f"  python scriptorium.py --separar livro/livro.md\n\n"
            "Saída por PDF:\n"
            "  <pasta>/<nome>/<nome>.md e, quando houver imagens,\n"
            "  <pasta>/<nome>/<nome>_images/ com referências relativas no Markdown.\n\n"
            "Códigos de saída: 0 = sucesso (pode haver avisos); 1 = uma ou mais "
            "falhas; 2 = uso/entrada inválidos ou diálogo indisponível; "
            "3 = saída existente sem --sobrescrever."
        ),
        add_help=False,
        formatter_class=argparse.RawDescriptionHelpFormatter,
    )
    parser.add_argument(
        "-h",
        "--help",
        action="help",
        help="mostra esta ajuda e sai",
    )
    parser.add_argument(
        "--versao",
        action="version",
        version=f"{PROG} {VERSION}",
        help="mostra a versão e sai",
    )
    parser.add_argument(
        "entradas",
        nargs="*",
        metavar="PDF_OU_DIRETORIO",
        help=(
            "um ou mais arquivos PDF ou diretórios. Sem entradas, abre o diálogo "
            "gráfico de seleção (quando disponível)."
        ),
    )
    parser.add_argument(
        "--recursivo",
        action="store_true",
        help="ao receber diretórios, inclui subpastas na busca por PDFs.",
    )
    parser.add_argument(
        "--sobrescrever",
        action="store_true",
        help=(
            "substitui explicitamente um Markdown e/ou pasta de imagens já "
            "existentes; sem esta opção a saída existente é preservada e vira conflito."
        ),
    )
    parser.add_argument(
        "--sem-ocr",
        action="store_true",
        help=(
            "não tenta OCR automático em páginas sem texto útil; essas páginas "
            "ficam registradas como aviso no Markdown e no resumo."
        ),
    )
    parser.add_argument(
        "--idioma-ocr",
        default=DEFAULT_OCR_LANGUAGE,
        metavar="IDIOMAS",
        help=(
            "idiomas do Tesseract para OCR offline, separados por + "
            f"(padrão: {DEFAULT_OCR_LANGUAGE}). Só usa dados já instalados."
        ),
    )
    parser.add_argument(
        "--paginas-por-bloco",
        type=_positive_int,
        default=DEFAULT_CHUNK_PAGES,
        metavar="N",
        help=(
            "tamanho do bloco de páginas processado por vez, para reduzir memória "
            f"(padrão: {DEFAULT_CHUNK_PAGES})."
        ),
    )
    parser.add_argument(
        "--separar",
        metavar="MARKDOWN",
        help=(
            "separa o Markdown convertido em capítulos usando o sumário; gera "
            "uma pasta <nome>_capitulos ao lado do arquivo."
        ),
    )
    return parser


def _print_result_summary(result: FileResult, out: TextIO) -> None:
    if result.status == "ok":
        pages = result.page_count
        images = result.image_count
        extras: list[str] = [f"{pages} página(s)", f"{images} imagem(ns)"]
        if result.ocr_pages:
            extras.append(
                "OCR aplicado nas páginas " + _format_page_ranges(result.ocr_pages)
            )
        if result.pages_without_ocr:
            extras.append(
                "sem OCR nas páginas "
                + _format_page_ranges(result.pages_without_ocr)
            )
        if result.empty_pages:
            extras.append(
                "páginas vazias " + _format_page_ranges(result.empty_pages)
            )
        extras.append(f"{len(result.warnings)} aviso(s)")
        out.write(f"[OK] {result.input_path}\n")
        out.write(f"     Markdown: {result.markdown_path}\n")
        if result.images_dir:
            out.write(f"     Imagens: {result.images_dir}\n")
        out.write("     " + " | ".join(extras) + "\n")
        for warning in result.warnings:
            out.write(f"     - Aviso: {warning}\n")
    elif result.status == "conflict":
        out.write(f"[CONFLITO] {result.input_path}\n")
        out.write(f"     {result.error}\n")
    else:
        out.write(f"[ERRO] {result.input_path}\n")
        out.write(f"     {result.error}\n")


def _print_summary(results: list[FileResult], out: TextIO) -> None:
    ok = [r for r in results if r.status == "ok"]
    conflicts = [r for r in results if r.status == "conflict"]
    errors = [r for r in results if r.status == "error"]
    total_pages = sum(r.page_count for r in ok)
    total_images = sum(r.image_count for r in ok)
    total_warnings = sum(len(r.warnings) for r in ok)
    out.write("\nResumo:\n")
    for result in results:
        _print_result_summary(result, out)
    out.write(
        "\nTotal: "
        f"{len(ok)} convertido(s), "
        f"{len(conflicts)} conflito(s) de sobrescrita, "
        f"{len(errors)} falha(s); "
        f"{total_pages} página(s) processada(s), "
        f"{total_images} imagem(ns) extraída(s), "
        f"{total_warnings} aviso(s).\n"
    )
    if any(r.pages_without_ocr for r in ok):
        out.write(
            "Observação: há páginas sem OCR; a conversão dessas páginas está "
            "incompleta e os avisos acima indicam como habilitar o OCR localmente.\n"
        )


def _determine_exit_code(results: list[FileResult]) -> int:
    if any(r.status == "error" for r in results):
        return EXIT_ERROR
    if any(r.status == "conflict" for r in results):
        return EXIT_OVERWRITE
    return EXIT_OK


def _run_conversions(
    pdfs: list[Path],
    options: ConversionOptions,
    out: TextIO,
    stderr: TextIO,
    initial_errors: list[FileResult] | None = None,
) -> tuple[list[FileResult], int]:
    results: list[FileResult] = list(initial_errors or [])
    try:
        ocr_setup = detect_ocr(options.ocr_language, enabled=options.ocr_enabled)
    except Exception as exc:
        ocr_setup = OcrSetup(
            available=False,
            requested=options.ocr_language,
            reason=f"falha ao detectar OCR local ({type(exc).__name__}: {exc}).",
        )
    if ocr_setup.available and ocr_setup.notes:
        for note in ocr_setup.notes:
            stderr.write(f"Aviso de OCR: {note}\n")

    claimed_outputs: dict[str, Path] = {}
    for pdf in pdfs:
        key = _norm_key(_markdown_path_for(pdf))
        if key in claimed_outputs:
            result = FileResult(
                input_path=str(pdf.resolve()),
                status="error",
                error=(
                    "Conflito de nome de saída: "
                    f"{pdf} e {claimed_outputs[key]} gerariam o mesmo Markdown "
                    f"{_markdown_path_for(pdf)}. Renomeie um dos PDFs."
                ),
            )
            results.append(result)
            continue
        claimed_outputs[key] = pdf
        out.write(f"Convertendo: {pdf.resolve()}\n")
        out.flush()
        result = convert_pdf(pdf, options, ocr_setup=ocr_setup)
        results.append(result)
    return results, _determine_exit_code(results)


def main(argv: list[str] | None = None, *, out: TextIO | None = None, err: TextIO | None = None) -> int:
    stdout = out if out is not None else sys.stdout
    stderr = err if err is not None else sys.stderr
    parser = build_parser()
    args = parser.parse_args(argv)

    if args.separar:
        try:
            output_dir = split_markdown_chapters(
                Path(args.separar), overwrite=bool(args.sobrescrever)
            )
        except ChapterSplitError as exc:
            stderr.write(f"erro: {exc}\n")
            return EXIT_OVERWRITE if "já existe" in str(exc) else EXIT_ERROR
        stdout.write(f"Separação concluída: {output_dir}\n")
        return EXIT_OK

    entries: list[str] = list(args.entradas)
    if not entries:
        try:
            selected = select_pdfs_dialog()
        except DialogUnavailableError as exc:
            stderr.write(
                f"erro: diálogo gráfico indisponível ({exc}).\n"
                "Informe os PDFs ou diretórios pela linha de comando. Exemplo:\n"
                "  python scriptorium.py livro.pdf\n"
                "Use --help para ver todas as opções.\n"
            )
            return EXIT_USAGE
        if not selected:
            stdout.write("Nenhum PDF selecionado. Nada foi convertido.\n")
            return EXIT_OK
        entries = [str(path) for path in selected]

    pdfs, input_errors = collect_inputs(
        entries,
        recursive=bool(args.recursivo),
    )
    options = ConversionOptions(
        overwrite=bool(args.sobrescrever),
        recursive=bool(args.recursivo),
        ocr_enabled=not bool(args.sem_ocr),
        ocr_language=str(args.idioma_ocr),
        chunk_pages=int(args.paginas_por_bloco),
    )
    if not pdfs and not input_errors:
        stderr.write("erro: nenhuma entrada para converter.\n")
        return EXIT_USAGE
    if not pdfs and input_errors:
        _print_summary(input_errors, stdout)
        return EXIT_ERROR

    results, code = _run_conversions(
        pdfs, options, stdout, stderr, initial_errors=input_errors
    )
    _print_summary(results, stdout)
    return code


def _configure_stdio() -> None:
    for stream in (sys.stdout, sys.stderr):
        reconfigure = getattr(stream, "reconfigure", None)
        if callable(reconfigure):
            try:
                reconfigure(encoding="utf-8", errors="replace")
            except Exception:
                pass


if __name__ == "__main__":
    _configure_stdio()
    raise SystemExit(main())
