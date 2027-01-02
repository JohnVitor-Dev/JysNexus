"""Testes locais e sem rede da ferramenta Scriptorium.

Todos os PDFs usados como entrada são sintéticos, gerados em diretórios
temporários com PyMuPDF. Nenhum livro/PDF externo é usado como fixture.
"""

from __future__ import annotations

import io
import os
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

TOOL_DIR = Path(__file__).resolve().parents[1]
if str(TOOL_DIR) not in sys.path:
    sys.path.insert(0, str(TOOL_DIR))

os.environ.setdefault("PYMUPDF_SUGGEST_LAYOUT_ANALYZER", "0")

import scriptorium as mod  # noqa: E402
import pymupdf  # noqa: E402

UNAVAILABLE_OCR = mod.OcrSetup(
    available=False,
    reason="Tesseract OCR/dados de idioma não encontrados localmente.",
)


def _png_bytes(label: str = "Imagem", width: int = 240, height: int = 150) -> bytes:
    source = pymupdf.open()
    try:
        page = source.new_page(width=width, height=height)
        page.draw_rect(
            page.rect,
            color=(0.15, 0.25, 0.6),
            fill=(0.85, 0.88, 1.0),
        )
        page.insert_text((18, height * 0.55), label, fontsize=20)
        return page.get_pixmap(dpi=100).tobytes("png")
    finally:
        source.close()


def _create_pdf(
    path: Path,
    pages: list[dict],
    *,
    title: str = "",
    author: str = "",
    toc: list | None = None,
) -> Path:
    """Gera um PDF sintético; cada item de pages descreve uma página."""
    path.parent.mkdir(parents=True, exist_ok=True)
    doc = pymupdf.open()
    try:
        for spec in pages:
            page = doc.new_page()
            if spec.get("blank"):
                continue
            y = 72
            text = spec.get("text", "")
            for line in str(text).splitlines():
                page.insert_text((72, y), line, fontsize=12)
                y += 22
            for rect, label in spec.get("images", []):
                page.insert_image(pymupdf.Rect(*rect), stream=_png_bytes(label))
            if spec.get("full_page_scan"):
                scan_page = pymupdf.open()
                try:
                    sp = scan_page.new_page(width=400, height=500)
                    sp.insert_text((40, 80), spec.get("scan_label", "Pagina Escaneada"), fontsize=22)
                    sp.insert_text(
                        (40, 125),
                        "Texto rasterizado dentro da imagem escaneada",
                        fontsize=13,
                    )
                    scan_bytes = sp.get_pixmap(dpi=110).tobytes("png")
                finally:
                    scan_page.close()
                page.insert_image(page.rect, stream=scan_bytes)
            if spec.get("table"):
                x0, y0, cw, ch = 72.0, 72.0, 120.0, 24.0
                rows = spec["table"]
                nr, nc = len(rows), len(rows[0])
                for r in range(nr + 1):
                    page.draw_line((x0, y0 + r * ch), (x0 + nc * cw, y0 + r * ch))
                for c in range(nc + 1):
                    page.draw_line((x0 + c * cw, y0), (x0 + c * cw, y0 + nr * ch))
                for r, row in enumerate(rows):
                    for c, value in enumerate(row):
                        page.insert_text(
                            (x0 + c * cw + 5, y0 + r * ch + 16),
                            str(value),
                            fontsize=11,
                        )
        metadata = {}
        if title:
            metadata["title"] = title
        if author:
            metadata["author"] = author
        if metadata:
            doc.set_metadata(metadata)
        if toc:
            doc.set_toc(toc)
        doc.save(str(path))
    finally:
        doc.close()
    return path


def _plain_text_pdf(path: Path, pages_text: list[str], **kwargs) -> Path:
    return _create_pdf(
        path,
        [{"text": text} for text in pages_text],
        **kwargs,
    )


def _expected_out_dir(pdf: Path) -> Path:
    return pdf.parent / pdf.stem


def _expected_md(pdf: Path) -> Path:
    return _expected_out_dir(pdf) / f"{pdf.stem}.md"


def _expected_images(pdf: Path) -> Path:
    return _expected_out_dir(pdf) / f"{pdf.stem}_images"


def _parse_image_links(markdown: str) -> list[tuple[str, str]]:
    links = []
    for match in mod._IMAGE_LINK_RE.finditer(markdown):
        alt = match.group(0)[2 : match.group(0).index("](")]
        dest = (match.group(1) or match.group(2) or "").strip()
        links.append((alt, dest))
    return links


class TempDirTestCase(unittest.TestCase):
    def setUp(self) -> None:
        self.tmp = Path(tempfile.mkdtemp(prefix="pdf-to-md-test-"))
        self.addCleanup(self._cleanup)

    def _cleanup(self) -> None:
        shutil.rmtree(self.tmp, ignore_errors=True)


class TextLayoutMetadataTests(TempDirTestCase):
    def test_text_pdf_with_metadata_toc_and_order(self) -> None:
        pdf = _plain_text_pdf(
            self.tmp / "livro de teste.pdf",
            [
                "Capitulo Um\nEsta e a primeira pagina com texto suficiente para extracao.",
                "Capitulo Dois\nEsta e a segunda pagina com texto suficiente para extracao.",
            ],
            title="Livro de Teste",
            author="Autora Teste",
            toc=[[1, "Capitulo Um", 1], [1, "Capitulo Dois", 2]],
        )
        result = mod.convert_pdf(
            pdf,
            mod.ConversionOptions(ocr_enabled=False),
            ocr_setup=UNAVAILABLE_OCR,
        )
        self.assertEqual(result.status, "ok", result.error)
        self.assertEqual(result.page_count, 2)
        self.assertEqual(result.image_count, 0)
        self.assertIsNone(result.images_dir)
        self.assertEqual(result.warnings, [])
        md_path = _expected_md(pdf)
        self.assertTrue(md_path.is_file())
        self.assertTrue(Path(result.markdown_path).is_absolute())
        self.assertFalse(_expected_images(pdf).exists())
        self.assertFalse((self.tmp / "livro de teste.md").exists())
        md = md_path.read_text(encoding="utf-8")
        self.assertIn("# Livro de Teste", md)
        self.assertIn("**Arquivo:** livro de teste.pdf", md)
        self.assertIn("**Autor:** Autora Teste", md)
        self.assertIn("## Sumário", md)
        self.assertIn("Capitulo Um — página 1", md)
        self.assertIn("Capitulo Dois — página 2", md)
        self.assertIn("<!-- Página 1 de 2 -->", md)
        self.assertIn("<!-- Página 2 de 2 -->", md)
        idx1 = md.index("Esta e a primeira pagina")
        idx2 = md.index("Esta e a segunda pagina")
        marker1 = md.index("<!-- Página 1 de 2 -->")
        marker2 = md.index("<!-- Página 2 de 2 -->")
        self.assertLess(marker1, idx1)
        self.assertLess(idx1, marker2)
        self.assertLess(marker2, idx2)
        self.assertNotIn("Aviso (página", md)

    def test_tables_are_kept_in_markdown(self) -> None:
        pdf = _create_pdf(
            self.tmp / "tabela.pdf",
            [
                {
                    "table": [
                        ["Nome", "Valor"],
                        ["Alfa", "10"],
                        ["Beta", "20"],
                    ]
                }
            ],
        )
        result = mod.convert_pdf(
            pdf,
            mod.ConversionOptions(ocr_enabled=False),
            ocr_setup=UNAVAILABLE_OCR,
        )
        self.assertEqual(result.status, "ok", result.error)
        md = _expected_md(pdf).read_text(encoding="utf-8")
        self.assertIn("Nome", md)
        self.assertIn("Valor", md)
        self.assertIn("Alfa", md)
        self.assertIn("Beta", md)
        self.assertTrue(any(line.startswith("|") for line in md.splitlines()))


class ImageExtractionTests(TempDirTestCase):
    def test_images_extracted_separately_with_relative_refs(self) -> None:
        pdf = _create_pdf(
            self.tmp / "Meu Livro Ação.pdf",
            [
                {
                    "text": "Página com duas imagens e texto digital suficiente.",
                    "images": [
                        ((72, 160, 272, 260), "Figura Um"),
                        ((322, 160, 522, 260), "Figura Dois"),
                    ],
                }
            ],
        )
        result = mod.convert_pdf(
            pdf,
            mod.ConversionOptions(ocr_enabled=False),
            ocr_setup=UNAVAILABLE_OCR,
        )
        self.assertEqual(result.status, "ok", result.error)
        self.assertEqual(result.page_count, 1)
        self.assertEqual(result.image_count, 2)
        images_dir = _expected_images(pdf)
        self.assertTrue(images_dir.is_dir())
        self.assertEqual(result.images_dir, str(images_dir))
        md = _expected_md(pdf).read_text(encoding="utf-8")
        self.assertNotIn(str(self.tmp), md)
        self.assertNotIn("raw_images", md)
        links = _parse_image_links(md)
        self.assertEqual(len(links), 2)
        expected_names = [
            "Meu Livro Ação_images/pagina-001-imagem-01.png",
            "Meu Livro Ação_images/pagina-001-imagem-02.png",
        ]
        for (alt, dest), expected in zip(links, expected_names):
            self.assertEqual(dest, expected)
            self.assertNotIn("\\", dest)
            self.assertFalse(Path(dest).is_absolute())
            target = _expected_out_dir(pdf) / dest
            self.assertTrue(target.is_file(), dest)
            self.assertTrue(target.read_bytes().startswith(b"\x89PNG\r\n\x1a\n"))
            self.assertIn("página 1", alt)
        self.assertIn("Imagem 1 da página 1", links[0][0])
        self.assertIn("Imagem 2 da página 1", links[1][0])


class DigitalTextOverImageTests(TempDirTestCase):
    def test_digital_text_drawn_over_image_is_preserved(self) -> None:
        pdf = self.tmp / "sobreposicao.pdf"
        doc = pymupdf.open()
        try:
            page = doc.new_page()
            page.insert_image(
                pymupdf.Rect(72, 140, 372, 340),
                stream=_png_bytes("Fundo"),
            )
            page.insert_text(
                (90, 240),
                "Texto digital sobre a imagem que precisa permanecer no markdown.",
                fontsize=12,
            )
            doc.save(str(pdf))
        finally:
            doc.close()
        result = mod.convert_pdf(
            pdf,
            mod.ConversionOptions(ocr_enabled=False),
            ocr_setup=UNAVAILABLE_OCR,
        )
        self.assertEqual(result.status, "ok", result.error)
        self.assertEqual(result.image_count, 1)
        md = _expected_md(pdf).read_text(encoding="utf-8")
        self.assertIn(
            "Texto digital sobre a imagem que precisa permanecer no markdown.", md
        )
        self.assertEqual(md.count("Texto digital sobre a imagem"), 1)
        links = _parse_image_links(md)
        self.assertEqual(len(links), 1)
        self.assertEqual(links[0][1], "sobreposicao_images/pagina-001-imagem-01.png")
        self.assertTrue((_expected_out_dir(pdf) / links[0][1]).is_file())


class ScannedEmptyAndOcrTests(TempDirTestCase):
    def _mixed_pdf(self) -> Path:
        return _create_pdf(
            self.tmp / "misto.pdf",
            [
                {"text": "Primeira pagina normal com texto suficiente para extracao."},
                {"blank": True},
                {"full_page_scan": True},
            ],
        )

    def test_blank_and_scanned_pages_report_without_ocr(self) -> None:
        pdf = self._mixed_pdf()
        result = mod.convert_pdf(
            pdf,
            mod.ConversionOptions(ocr_enabled=False),
            ocr_setup=mod.OcrSetup(available=False, reason=UNAVAILABLE_OCR.reason),
        )
        self.assertEqual(result.status, "ok", result.error)
        self.assertEqual(result.page_count, 3)
        self.assertEqual(result.empty_pages, [2])
        self.assertEqual(result.pages_without_ocr, [3])
        self.assertEqual(result.ocr_pages, [])
        self.assertEqual(result.image_count, 1)
        self.assertTrue(
            any("Páginas sem OCR: 3" in warning for warning in result.warnings)
        )
        self.assertTrue(
            any("TESSDATA_PREFIX" in warning for warning in result.warnings)
        )
        md = _expected_md(pdf).read_text(encoding="utf-8")
        self.assertIn("> *Página vazia (sem texto nem imagens).*", md)
        self.assertIn("<!-- Página 3 de 3 -->", md)
        self.assertIn("**Aviso (página 3):** sem texto extraível; OCR não aplicado.", md)
        self.assertIn("por.traineddata", md)
        links = _parse_image_links(md)
        self.assertEqual(len(links), 1)
        self.assertEqual(links[0][1], "misto_images/pagina-003-imagem-01.png")
        self.assertTrue((_expected_out_dir(pdf) / links[0][1]).is_file())

    def test_cli_report_lists_pages_without_ocr_and_how_to_enable(self) -> None:
        pdf = self._mixed_pdf()
        out, err = io.StringIO(), io.StringIO()
        with mock.patch.object(mod, "detect_ocr", return_value=UNAVAILABLE_OCR):
            code = mod.main([str(pdf)], out=out, err=err)
        self.assertEqual(code, mod.EXIT_OK)
        text = out.getvalue()
        self.assertIn("[OK]", text)
        self.assertIn(str(pdf.resolve()), text)
        self.assertIn(str(_expected_md(pdf).resolve()), text)
        self.assertIn("sem OCR nas páginas 3", text)
        self.assertIn("Páginas sem OCR: 3", text)
        self.assertIn("Tesseract", text)
        self.assertIn("TESSDATA_PREFIX", text)
        self.assertIn("não baixa nada", text)
        self.assertIn("conversão dessas páginas está incompleta", text)

    def test_ocr_success_path_uses_local_text_and_keeps_image_ref(self) -> None:
        pdf = self._mixed_pdf()
        setup = mod.OcrSetup(
            available=True,
            tessdata=str(self.tmp),
            languages="por+eng",
            requested="por+eng",
        )
        with mock.patch.object(
            mod,
            "_ocr_page_text",
            return_value="Texto reconhecido por OCR na pagina escaneada.",
        ) as ocr_mock:
            result = mod.convert_pdf(
                pdf,
                mod.ConversionOptions(ocr_enabled=True),
                ocr_setup=setup,
            )
        self.assertEqual(result.status, "ok", result.error)
        self.assertEqual(ocr_mock.call_count, 1)
        self.assertEqual(result.ocr_pages, [3])
        self.assertEqual(result.pages_without_ocr, [])
        md = _expected_md(pdf).read_text(encoding="utf-8")
        self.assertIn("<!-- OCR aplicado na página 3 (idioma: por+eng) -->", md)
        self.assertIn("Texto reconhecido por OCR na pagina escaneada.", md)
        self.assertNotIn("**Aviso (página 3):**", md)
        links = _parse_image_links(md)
        self.assertEqual(links[0][1], "misto_images/pagina-003-imagem-01.png")
        self.assertTrue((_expected_out_dir(pdf) / links[0][1]).is_file())

    def test_ocr_returning_no_text_is_reported_as_warning(self) -> None:
        pdf = _create_pdf(
            self.tmp / "escaneado.pdf",
            [{"full_page_scan": True}],
        )
        setup = mod.OcrSetup(
            available=True,
            tessdata=str(self.tmp),
            languages="eng",
            requested="eng",
        )
        with mock.patch.object(mod, "_ocr_page_text", return_value="   \n"):
            result = mod.convert_pdf(pdf, mod.ConversionOptions(), ocr_setup=setup)
        self.assertEqual(result.status, "ok", result.error)
        self.assertEqual(result.pages_without_ocr, [1])
        self.assertTrue(any("OCR não reconheceu texto útil" in w for w in result.warnings))
        md = _expected_md(pdf).read_text(encoding="utf-8")
        self.assertIn("OCR não reconheceu texto útil", md)

    def test_zero_page_pdf_generates_header_with_warning(self) -> None:
        pdf = self.tmp / "vazio.pdf"
        pdf.write_bytes(b"%PDF-1.7\n1 0 obj\n<<>>\nendobj\n%%EOF\n")
        result = mod.convert_pdf(
            pdf,
            mod.ConversionOptions(ocr_enabled=False),
            ocr_setup=UNAVAILABLE_OCR,
        )
        self.assertEqual(result.status, "ok", result.error)
        self.assertEqual(result.page_count, 0)
        self.assertEqual(result.image_count, 0)
        self.assertTrue(any("PDF sem páginas" in w for w in result.warnings))
        md = _expected_md(pdf).read_text(encoding="utf-8")
        self.assertIn("# vazio", md)
        self.assertIn("*PDF sem páginas.*", md)
        self.assertFalse(_expected_images(pdf).exists())


class OcrDetectionTests(TempDirTestCase):
    def _detect(self, language: str = "por+eng", enabled: bool = True, env=None):
        with mock.patch.object(mod, "_system_tessdata_dirs", return_value=[]):
            return mod.detect_ocr(
                language,
                enabled=enabled,
                env={} if env is None else env,
                find_executable=lambda _name: None,
            )

    def test_unavailable_when_no_tesseract_or_tessdata(self) -> None:
        setup = self._detect()
        self.assertFalse(setup.available)
        self.assertIn("Tesseract", setup.reason or "")

    def test_disabled_by_flag(self) -> None:
        setup = self._detect(enabled=False)
        self.assertFalse(setup.available)
        self.assertIn("--sem-ocr", setup.reason or "")

    def test_available_with_env_tessdata_and_both_languages(self) -> None:
        tessdata = self.tmp / "tessdata"
        tessdata.mkdir()
        (tessdata / "por.traineddata").write_bytes(b"")
        (tessdata / "eng.traineddata").write_bytes(b"")
        setup = self._detect(env={"TESSDATA_PREFIX": str(tessdata)})
        self.assertTrue(setup.available)
        self.assertEqual(Path(setup.tessdata or ""), tessdata)
        self.assertEqual(setup.languages, "por+eng")
        self.assertEqual(setup.notes, [])

    def test_partial_language_fallback_reports_note(self) -> None:
        tessdata = self.tmp / "tessdata"
        tessdata.mkdir()
        (tessdata / "eng.traineddata").write_bytes(b"")
        setup = self._detect(env={"TESSDATA_PREFIX": str(tessdata)})
        self.assertTrue(setup.available)
        self.assertEqual(setup.languages, "eng")
        self.assertTrue(any("por" in note for note in setup.notes))

    def test_missing_requested_languages_explains_available(self) -> None:
        tessdata = self.tmp / "tessdata"
        tessdata.mkdir()
        (tessdata / "deu.traineddata").write_bytes(b"")
        setup = self._detect(env={"TESSDATA_PREFIX": str(tessdata)})
        self.assertFalse(setup.available)
        reason = setup.reason or ""
        self.assertIn("por.traineddata", reason)
        self.assertIn("eng.traineddata", reason)
        self.assertIn("deu", reason)

    def test_invalid_language_name_is_rejected(self) -> None:
        setup = self._detect(language="por;rm -rf")
        self.assertFalse(setup.available)
        self.assertIn("inválido", setup.reason or "")


class ErrorHandlingBatchTests(TempDirTestCase):
    def test_invalid_corrupt_encrypted_and_missing_do_not_break_batch(self) -> None:
        valid_a = _plain_text_pdf(
            self.tmp / "a_valido.pdf",
            ["Primeiro PDF valido com texto suficiente para extracao."],
        )
        valid_b = _plain_text_pdf(
            self.tmp / "b_valido.pdf",
            ["Segundo PDF valido com texto suficiente para extracao."],
        )
        invalid = self.tmp / "invalido.pdf"
        invalid.write_bytes(b"isto nao e um PDF")
        corrupt = self.tmp / "corrompido.pdf"
        corrupt.write_bytes(valid_a.read_bytes()[:60])
        encrypted = self.tmp / "criptografado.pdf"
        doc = pymupdf.open()
        try:
            page = doc.new_page()
            page.insert_text((72, 72), "Texto protegido por senha suficiente.", fontsize=12)
            doc.save(
                str(encrypted),
                encryption=pymupdf.PDF_ENCRYPT_AES_256,
                owner_pw="dono",
                user_pw="segredo",
            )
        finally:
            doc.close()
        missing = self.tmp / "nao_existe.pdf"

        out, err = io.StringIO(), io.StringIO()
        code = mod.main(
            [
                "--sem-ocr",
                str(valid_a),
                str(invalid),
                str(missing),
                str(corrupt),
                str(encrypted),
                str(valid_b),
            ],
            out=out,
            err=err,
        )
        self.assertEqual(code, mod.EXIT_ERROR)
        self.assertTrue(_expected_md(valid_a).is_file())
        self.assertTrue(_expected_md(valid_b).is_file())
        self.assertFalse(_expected_md(invalid).exists())
        self.assertFalse(_expected_md(corrupt).exists())
        self.assertFalse(_expected_md(encrypted).exists())
        text = out.getvalue()
        self.assertIn("[ERRO]", text)
        self.assertIn("2 convertido(s)", text)
        self.assertIn("4 falha(s)", text)
        self.assertIn("PDF inválido, corrompido ou inacessível", text)
        self.assertIn("Caminho não encontrado", text)
        self.assertIn("criptografado/protegido por senha", text)
        self.assertIn("sem a senha", text)

    def test_non_pdf_extension_and_non_pdf_content_rejected(self) -> None:
        txt = self.tmp / "nota.txt"
        txt.write_text("não é pdf", encoding="utf-8")
        fake = self.tmp / "falso.pdf"
        fake.write_bytes(b"nao e pdf")
        out, err = io.StringIO(), io.StringIO()
        code = mod.main([str(txt), str(fake)], out=out, err=err)
        self.assertEqual(code, mod.EXIT_ERROR)
        summary = out.getvalue()
        self.assertIn("não tem extensão .pdf", summary)
        self.assertIn("PDF inválido, corrompido ou inacessível", summary)

    def test_unreadable_input_directory_reports_error_and_continues(self) -> None:
        blocked = self.tmp / "sem_permissao"
        blocked.mkdir()
        valid = _plain_text_pdf(
            self.tmp / "ok.pdf",
            ["PDF valido em lote com diretorio sem permissao."],
        )
        out, err = io.StringIO(), io.StringIO()
        original_scandir = os.scandir

        def fake_scandir(path):
            if Path(path) == blocked:
                raise PermissionError("acesso negado")
            return original_scandir(path)

        with mock.patch.object(mod.os, "scandir", side_effect=fake_scandir):
            code = mod.main(["--sem-ocr", str(blocked), str(valid)], out=out, err=err)
        self.assertEqual(code, mod.EXIT_ERROR)
        self.assertTrue(_expected_md(valid).is_file())
        summary = out.getvalue()
        self.assertIn("Sem permissão para ler o diretório", summary)
        self.assertIn("1 convertido(s)", summary)
        self.assertIn("1 falha(s)", summary)

    def test_output_directory_permission_error_keeps_existing_output(self) -> None:
        pdf = _plain_text_pdf(
            self.tmp / "protegido.pdf",
            ["Texto original do livro com conteudo suficiente."],
        )
        md = _expected_md(pdf)
        md.parent.mkdir(parents=True, exist_ok=True)
        md.write_text("SENTINELA ORIGINAL", encoding="utf-8")
        result = mod.convert_pdf(
            pdf,
            mod.ConversionOptions(overwrite=True, ocr_enabled=False),
            ocr_setup=UNAVAILABLE_OCR,
        )
        # Sanidade: sem o patch a sobrescrita funcionaria; aqui forçamos falha de escrita.
        self.assertEqual(result.status, "ok", result.error)
        md.write_text("SENTINELA ORIGINAL", encoding="utf-8")
        with mock.patch.object(
            mod.shutil, "copyfile", side_effect=PermissionError("acesso negado")
        ):
            result = mod.convert_pdf(
                pdf,
                mod.ConversionOptions(overwrite=True, ocr_enabled=False),
                ocr_setup=UNAVAILABLE_OCR,
            )
        self.assertEqual(result.status, "error")
        self.assertIn("Sem permissão para gravar a saída", result.error or "")
        self.assertEqual(md.read_text(encoding="utf-8"), "SENTINELA ORIGINAL")


class OverwriteProtectionTests(TempDirTestCase):
    def test_existing_markdown_blocks_without_flag_and_is_preserved(self) -> None:
        pdf = _plain_text_pdf(
            self.tmp / "livro.pdf",
            ["Conteudo novo do livro com texto suficiente para extracao."],
        )
        md = _expected_md(pdf)
        md.parent.mkdir(parents=True, exist_ok=True)
        md.write_text("NAO SOBRESCREVER", encoding="utf-8")
        out, err = io.StringIO(), io.StringIO()
        code = mod.main(["--sem-ocr", str(pdf)], out=out, err=err)
        self.assertEqual(code, mod.EXIT_OVERWRITE)
        self.assertEqual(md.read_text(encoding="utf-8"), "NAO SOBRESCREVER")
        summary = out.getvalue()
        self.assertIn("[CONFLITO]", summary)
        self.assertIn("--sobrescrever", summary)

    def test_existing_images_directory_blocks_and_overwrite_replaces_it(self) -> None:
        pdf = _create_pdf(
            self.tmp / "ilustrado.pdf",
            [
                {
                    "text": "Livro ilustrado com texto suficiente para extracao.",
                    "images": [((72, 160, 272, 260), "Figura")],
                }
            ],
        )
        md = _expected_md(pdf)
        images_dir = _expected_images(pdf)
        images_dir.mkdir(parents=True)
        old_file = images_dir / "arquivo_antigo.png"
        old_file.write_bytes(b"antigo")

        out, err = io.StringIO(), io.StringIO()
        code = mod.main(["--sem-ocr", str(pdf)], out=out, err=err)
        self.assertEqual(code, mod.EXIT_OVERWRITE)
        self.assertFalse(md.exists())
        self.assertTrue(old_file.is_file())
        self.assertIn("ilustrado_images", out.getvalue())

        out2, err2 = io.StringIO(), io.StringIO()
        code2 = mod.main(["--sem-ocr", "--sobrescrever", str(pdf)], out=out2, err=err2)
        self.assertEqual(code2, mod.EXIT_OK, out2.getvalue() + err2.getvalue())
        self.assertTrue(md.is_file())
        self.assertFalse(old_file.exists())
        new_images = sorted(p.name for p in images_dir.iterdir())
        self.assertEqual(new_images, ["pagina-001-imagem-01.png"])
        self.assertNotIn("NAO SOBRESCREVER", md.read_text(encoding="utf-8"))

    def test_overwrite_failure_on_corrupt_pdf_preserves_old_output(self) -> None:
        pdf = self.tmp / "antigo.pdf"
        pdf.write_bytes(b"arquivo quebrado")
        md = _expected_md(pdf)
        md.parent.mkdir(parents=True, exist_ok=True)
        md.write_text("CONTEUDO ANTIGO", encoding="utf-8")
        out, err = io.StringIO(), io.StringIO()
        code = mod.main(["--sobrescrever", str(pdf)], out=out, err=err)
        self.assertEqual(code, mod.EXIT_ERROR)
        self.assertEqual(md.read_text(encoding="utf-8"), "CONTEUDO ANTIGO")


class NamesAndBatchTests(TempDirTestCase):
    def test_same_basename_spaces_unicode_in_different_directories(self) -> None:
        name = "Livro Ação (Edição 1).pdf"
        pdf_a = _create_pdf(
            self.tmp / "pasta um" / name,
            [
                {
                    "text": "Primeiro livro com acentuacao e texto suficiente.",
                    "images": [((72, 160, 272, 260), "Figura A")],
                }
            ],
        )
        pdf_b = _create_pdf(
            self.tmp / "pasta dois" / name,
            [
                {
                    "text": "Segundo livro com acentuacao e texto suficiente.",
                    "images": [((72, 160, 272, 260), "Figura B")],
                }
            ],
        )
        out, err = io.StringIO(), io.StringIO()
        code = mod.main(["--sem-ocr", str(pdf_a), str(pdf_b)], out=out, err=err)
        self.assertEqual(code, mod.EXIT_OK, out.getvalue() + err.getvalue())
        summary = out.getvalue()
        self.assertIn("2 convertido(s)", summary)
        self.assertIn(str(pdf_a.resolve()), summary)
        self.assertIn(str(pdf_b.resolve()), summary)
        for pdf, text in (
            (pdf_a, "Primeiro livro"),
            (pdf_b, "Segundo livro"),
        ):
            md = _expected_md(pdf)
            self.assertTrue(md.is_file(), md)
            content = md.read_text(encoding="utf-8")
            self.assertIn(text, content)
            links = _parse_image_links(content)
            self.assertEqual(len(links), 1)
            self.assertEqual(
                links[0][1],
                f"{pdf.stem}_images/pagina-001-imagem-01.png",
            )
            self.assertTrue((_expected_out_dir(pdf) / links[0][1]).is_file())
        self.assertTrue(_expected_images(pdf_a).is_dir())
        self.assertTrue(_expected_images(pdf_b).is_dir())

    def test_duplicate_input_is_processed_once(self) -> None:
        pdf = _plain_text_pdf(
            self.tmp / "unico.pdf",
            ["Conteudo unico com texto suficiente para extracao."],
        )
        out, err = io.StringIO(), io.StringIO()
        code = mod.main(["--sem-ocr", str(pdf), str(pdf)], out=out, err=err)
        self.assertEqual(code, mod.EXIT_OK, out.getvalue() + err.getvalue())
        summary = out.getvalue()
        self.assertEqual(summary.count("Convertendo:"), 1)
        self.assertIn("1 convertido(s)", summary)

    def test_directory_input_and_recursive_option(self) -> None:
        root = self.tmp / "biblioteca"
        top = _plain_text_pdf(
            root / "topo.pdf",
            ["Livro no topo da biblioteca com texto suficiente."],
        )
        nested = _plain_text_pdf(
            root / "subpasta" / "fundo.pdf",
            ["Livro na subpasta da biblioteca com texto suficiente."],
        )
        out1, err1 = io.StringIO(), io.StringIO()
        code1 = mod.main(["--sem-ocr", str(root)], out=out1, err=err1)
        self.assertEqual(code1, mod.EXIT_OK, out1.getvalue() + err1.getvalue())
        self.assertTrue(_expected_md(top).is_file())
        self.assertFalse(_expected_md(nested).exists())

        out2, err2 = io.StringIO(), io.StringIO()
        code2 = mod.main(
            ["--sem-ocr", "--recursivo", str(root)], out=out2, err=err2
        )
        self.assertEqual(code2, mod.EXIT_OVERWRITE)
        self.assertIn("[CONFLITO]", out2.getvalue())
        # O PDF aninhado é processado mesmo quando o do topo está em conflito.
        self.assertTrue(_expected_md(nested).is_file())

    def test_conflicting_output_names_between_distinct_inputs(self) -> None:
        # Simula dois PDFs cujos caminhos normalizam para a mesma chave de saída
        # (caso possível em sistemas sensíveis a maiúsculas ou via alias).
        first = _plain_text_pdf(
            self.tmp / "pasta_um" / "nome.pdf",
            ["Primeiro arquivo com texto suficiente para extracao."],
        )
        second = _plain_text_pdf(
            self.tmp / "pasta_dois" / "nome.pdf",
            ["Segundo arquivo com texto suficiente para extracao."],
        )
        out, err = io.StringIO(), io.StringIO()
        with mock.patch.object(mod, "_norm_key", return_value="chave-de-saida-repetida"):
            results, code = mod._run_conversions(
                [first, second],
                mod.ConversionOptions(ocr_enabled=False),
                out,
                err,
            )
        self.assertEqual(code, mod.EXIT_ERROR)
        statuses = {Path(r.input_path).parent.name: r.status for r in results}
        self.assertEqual(statuses["pasta_um"], "ok")
        self.assertEqual(statuses["pasta_dois"], "error")
        conflicting = [r for r in results if r.status == "error"]
        self.assertEqual(len(conflicting), 1)
        self.assertIn("Conflito de nome de saída", conflicting[0].error or "")
        self.assertTrue(_expected_md(first).is_file())
        self.assertFalse(_expected_md(second).exists())


class ChunkingTests(TempDirTestCase):
    def test_pages_are_processed_in_chunks_and_keep_order(self) -> None:
        pdf = _plain_text_pdf(
            self.tmp / "grande.pdf",
            [
                f"Pagina numero {index} com texto suficiente para extracao."
                for index in range(1, 8)
            ],
        )
        original = mod.pymupdf4llm.to_markdown
        calls: list[list[int]] = []

        def wrapped(doc, **kwargs):
            calls.append(list(kwargs.get("pages") or []))
            return original(doc, **kwargs)

        with mock.patch.object(mod.pymupdf4llm, "to_markdown", side_effect=wrapped):
            result = mod.convert_pdf(
                pdf,
                mod.ConversionOptions(chunk_pages=2, ocr_enabled=False),
                ocr_setup=UNAVAILABLE_OCR,
            )
        self.assertEqual(result.status, "ok", result.error)
        self.assertEqual(result.page_count, 7)
        self.assertEqual(len(calls), 4)
        self.assertTrue(all(len(chunk) <= 2 for chunk in calls))
        self.assertEqual([p for chunk in calls for p in chunk], list(range(7)))
        md = _expected_md(pdf).read_text(encoding="utf-8")
        positions = []
        for page in range(1, 8):
            marker = f"<!-- Página {page} de 7 -->"
            self.assertIn(marker, md)
            positions.append(md.index(marker))
            self.assertIn(f"Pagina numero {page} ", md)
        self.assertEqual(positions, sorted(positions))


class DialogAndCliTests(TempDirTestCase):
    def test_no_args_uses_dialog_when_available(self) -> None:
        pdf = _plain_text_pdf(
            self.tmp / "dialogo.pdf",
            ["PDF selecionado pelo dialogo com texto suficiente."],
        )
        out, err = io.StringIO(), io.StringIO()
        with mock.patch.object(mod, "select_pdfs_dialog", return_value=[pdf]):
            code = mod.main(["--sem-ocr"], out=out, err=err)
        self.assertEqual(code, mod.EXIT_OK, out.getvalue() + err.getvalue())
        self.assertTrue(_expected_md(pdf).is_file())
        self.assertIn("1 convertido(s)", out.getvalue())
        # Sem entradas posicionais, mas com --sem-ocr, o diálogo também abre.
        out2, err2 = io.StringIO(), io.StringIO()
        with mock.patch.object(mod, "select_pdfs_dialog", return_value=[pdf]):
            code2 = mod.main([], out=out2, err=err2)
        self.assertEqual(code2, mod.EXIT_OVERWRITE)
        self.assertIn("[CONFLITO]", out2.getvalue())

    def test_dialog_canceled_and_dialog_unavailable(self) -> None:
        out, err = io.StringIO(), io.StringIO()
        with mock.patch.object(mod, "select_pdfs_dialog", return_value=[]):
            code = mod.main([], out=out, err=err)
        self.assertEqual(code, mod.EXIT_OK)
        self.assertIn("Nenhum PDF selecionado", out.getvalue())

        out2, err2 = io.StringIO(), io.StringIO()
        with mock.patch.object(
            mod,
            "select_pdfs_dialog",
            side_effect=mod.DialogUnavailableError("tkinter ausente"),
        ):
            code2 = mod.main([], out=out2, err=err2)
        self.assertEqual(code2, mod.EXIT_USAGE)
        message = err2.getvalue()
        self.assertIn("diálogo gráfico indisponível", message)
        self.assertIn("linha de comando", message)
        self.assertIn("scriptorium.py livro.pdf", message)

    def test_help_version_and_invalid_args(self) -> None:
        script = Path(mod.__file__).resolve()
        proc = subprocess.run(
            [sys.executable, str(script), "--help"],
            capture_output=True,
            text=True,
            encoding="utf-8",
            errors="replace",
            timeout=60,
        )
        self.assertEqual(proc.returncode, mod.EXIT_OK, proc.stderr)
        self.assertIn("uso:", proc.stdout)
        self.assertIn("opções:", proc.stdout)
        self.assertIn("--sobrescrever", proc.stdout)
        self.assertIn("--idioma-ocr", proc.stdout)
        self.assertIn("Códigos de saída", proc.stdout)

        version = subprocess.run(
            [sys.executable, str(script), "--versao"],
            capture_output=True,
            text=True,
            encoding="utf-8",
            errors="replace",
            timeout=60,
        )
        self.assertEqual(version.returncode, mod.EXIT_OK)
        self.assertIn(mod.VERSION, version.stdout)

        invalid = subprocess.run(
            [sys.executable, str(script), "--opcao-que-nao-existe"],
            capture_output=True,
            text=True,
            encoding="utf-8",
            errors="replace",
            timeout=60,
        )
        self.assertEqual(invalid.returncode, mod.EXIT_USAGE)
        self.assertIn("erro:", invalid.stderr)
        self.assertIn("não reconhecidos", invalid.stderr)

    def test_main_rejects_missing_and_non_pdf_inputs(self) -> None:
        missing = self.tmp / "sumiu.pdf"
        out, err = io.StringIO(), io.StringIO()
        code = mod.main([str(missing)], out=out, err=err)
        self.assertEqual(code, mod.EXIT_ERROR)
        self.assertIn("[ERRO]", out.getvalue())
        self.assertIn("Caminho não encontrado", out.getvalue())
        self.assertIn(str(missing.resolve()), out.getvalue())

        empty_dir = self.tmp / "sem_pdfs"
        empty_dir.mkdir()
        out2, err2 = io.StringIO(), io.StringIO()
        code2 = mod.main([str(empty_dir)], out=out2, err=err2)
        self.assertEqual(code2, mod.EXIT_ERROR)
        self.assertIn("Nenhum arquivo PDF encontrado", out2.getvalue())


class RootFolderAndChaptersTests(TempDirTestCase):
    def test_outputs_and_chapters_live_inside_pdf_root_folder(self) -> None:
        pdf = _create_pdf(
            self.tmp / "meu-livro.pdf",
            [
                {
                    "text": "Capitulo Um\nConteudo do primeiro capitulo com texto suficiente.",
                    "images": [((72, 160, 272, 260), "Figura Um")],
                },
                {
                    "text": "Capitulo Dois\nConteudo do segundo capitulo com texto suficiente.",
                },
            ],
            title="Meu Livro",
            toc=[[1, "Capitulo Um", 1], [1, "Capitulo Dois", 2]],
        )
        result = mod.convert_pdf(
            pdf,
            mod.ConversionOptions(ocr_enabled=False),
            ocr_setup=UNAVAILABLE_OCR,
        )
        self.assertEqual(result.status, "ok", result.error)
        out_dir = _expected_out_dir(pdf)
        md_path = _expected_md(pdf)
        images_dir = _expected_images(pdf)
        self.assertTrue(out_dir.is_dir())
        self.assertTrue(md_path.is_file())
        self.assertTrue(images_dir.is_dir())

        chapters_dir = mod.split_markdown_chapters(md_path)
        self.assertEqual(chapters_dir, out_dir / "meu-livro_capitulos")
        self.assertTrue(chapters_dir.is_dir())
        self.assertEqual(
            sorted(p.name for p in chapters_dir.iterdir()),
            ["01-capitulo-um.md", "02-capitulo-dois.md"],
        )
        # Somente o PDF e sua pasta raiz ficam no diretório original.
        self.assertEqual(
            sorted(p.name for p in self.tmp.iterdir()),
            ["meu-livro", "meu-livro.pdf"],
        )


if __name__ == "__main__":
    unittest.main()
