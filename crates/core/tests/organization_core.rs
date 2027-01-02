//! Testes da organização versionável do catálogo v2 (`docs/arquitetura.md` §7).

use jysnexus_core::model::{CoreConfig, CoreEvent, Tool, ToolCard, ToolSource, ToolType};
use jysnexus_core::organization::*;
use jysnexus_core::state::Store;
use jysnexus_core::{Core, ToolStatus};
use std::path::Path;
use std::time::Duration;

fn tool_card(id: &str, name: &str, tool_type: ToolType) -> ToolCard {
    ToolCard {
        schema_version: Some(2),
        id: id.into(),
        name: name.into(),
        tool_type,
        description: None,
        version: None,
        status: None,
        category: None,
        tags: None,
        users: None,
        link: None,
        notes: None,
        actions: None,
    }
}

fn make_tools(ids: &[&str]) -> Vec<Tool> {
    ids.iter()
        .map(|id| {
            Tool::from_card(
                tool_card(id, id, ToolType::Other),
                Path::new(".").to_path_buf(),
                ToolSource::External,
                true,
                vec![],
            )
        })
        .collect()
}

fn create_tool(tools_dir: &Path, id: &str, description: &str, readme: &str) {
    let dir = tools_dir.join(id);
    std::fs::create_dir_all(&dir).unwrap();
    let manifest = format!(
        r#"{{
  "id": "{id}",
  "name": "{id}",
  "type": "cli",
  "description": "{description}",
  "category": "exemplos"
}}"#
    );
    std::fs::write(dir.join("jys.json"), &manifest).unwrap();
    std::fs::write(dir.join("README.md"), readme).unwrap();
}

fn setup_workspace() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join("tools")).unwrap();
    dir
}

fn collection(id: &str, name: &str) -> CollectionInput {
    CollectionInput {
        id: Some(id.into()),
        name: name.into(),
        description: None,
        color: None,
    }
}

#[test]
fn arquivo_ausente_e_vazio_e_salvamento_e_estavel() {
    let ws = setup_workspace();
    let file = load_organization(ws.path()).unwrap();
    assert_eq!(file.schema_version, SCHEMA_VERSION);
    assert!(file.tools.is_empty());
    assert!(file.collections.is_empty());

    create_collection(ws.path(), &collection("estudos", "Estudos")).unwrap();
    update_tool_meta(
        ws.path(),
        "ferramenta-a",
        &ToolOrgPatch {
            status: Some(ToolStatus::Ready),
            favorite: Some(true),
            collections: Some(vec!["estudos".into()]),
            tags: Some(vec!["Python".into(), " python ".into(), "".into()]),
        },
    )
    .unwrap();
    let path = organization_file(ws.path());
    let first = std::fs::read_to_string(&path).unwrap();
    assert!(first.ends_with('\n'));
    let loaded = load_organization(ws.path()).unwrap();
    assert_eq!(loaded.tools["ferramenta-a"].tags, vec!["Python"]);
    assert_eq!(loaded.tools["ferramenta-a"].status, ToolStatus::Ready);
    assert!(loaded.tools["ferramenta-a"].favorite);

    save_organization(ws.path(), &loaded).unwrap();
    assert_eq!(first, std::fs::read_to_string(&path).unwrap());
}

#[test]
fn conciliacao_ficha_usa_status_tags_e_notes_como_default() {
    let ws = setup_workspace();
    let mut card = tool_card("com-ficha", "Com Ficha", ToolType::Cli);
    card.status = Some(ToolStatus::Ready);
    card.tags = Some(vec!["rust".into(), "cli".into()]);
    card.notes = Some("Notas da ficha".into());
    let tools = vec![Tool::from_card(
        card,
        ws.path().to_path_buf(),
        ToolSource::External,
        true,
        vec![],
    )];

    let view = organization_view(ws.path(), &tools);
    let entry = &view.tools["com-ficha"];
    assert_eq!(entry.status, ToolStatus::Ready);
    assert_eq!(entry.tags, vec!["rust", "cli"]);
    assert_eq!(entry.notes, "Notas da ficha");

    // Organização sobrepõe quando definida pelo usuário.
    update_tool_meta(
        ws.path(),
        "com-ficha",
        &ToolOrgPatch {
            status: Some(ToolStatus::Idea),
            tags: Some(vec!["custom".into()]),
            ..Default::default()
        },
    )
    .unwrap();
    let view = organization_view(ws.path(), &tools);
    let entry = &view.tools["com-ficha"];
    assert_eq!(entry.status, ToolStatus::Idea);
    assert_eq!(entry.tags, vec!["custom"]);
    assert_eq!(entry.notes, "Notas da ficha");
}

#[test]
fn arquivo_invalido_nunca_e_sobrescrito() {
    let ws = setup_workspace();
    let path = organization_file(ws.path());
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    for content in [
        "{ nao e json",
        r#"{"schemaVersion": 99, "collections": [], "tools": {}}"#,
        r#"{"schemaVersion": 1, "collections": [], "tools": {}, "extra": true}"#,
    ] {
        std::fs::write(&path, content).unwrap();
        assert_eq!(load_organization(ws.path()).unwrap_err().code(), "invalid_config");
        assert_eq!(std::fs::read_to_string(&path).unwrap(), content);
    }
    let view = organization_view(ws.path(), &make_tools(&["ferramenta-a"]));
    assert!(view.error.is_some());
    assert_eq!(view.tools["ferramenta-a"].status, ToolStatus::Development);
}

#[test]
fn status_favorito_colecoes_pagina_relacoes_e_orfaos() {
    let ws = setup_workspace();
    let valid = make_tools(&["ferramenta-a", "ferramenta-b"]);
    create_collection(ws.path(), &collection("estudos", "Estudos")).unwrap();
    update_tool_meta(
        ws.path(),
        "ferramenta-a",
        &ToolOrgPatch {
            status: Some(ToolStatus::Idea),
            collections: Some(vec!["estudos".into()]),
            ..Default::default()
        },
    )
    .unwrap();
    update_tool_page(
        ws.path(),
        "ferramenta-a",
        &ToolPageInput {
            purpose: "Serve para testar.".into(),
            pending: vec![PendingItem {
                id: "".into(),
                text: " Fazer A ".into(),
                done: false,
            }],
            ..Default::default()
        },
    )
    .unwrap();
    set_tool_relations(ws.path(), "ferramenta-a", &["ferramenta-b".into()]).unwrap();
    set_tool_relations(ws.path(), "ferramenta-b", &["antiga".into()]).unwrap();
    update_tool_meta(
        ws.path(),
        "antiga",
        &ToolOrgPatch {
            favorite: Some(true),
            ..Default::default()
        },
    )
    .unwrap();

    let view = organization_view(ws.path(), &valid);
    assert_eq!(view.tools["ferramenta-a"].status, ToolStatus::Idea);
    assert_eq!(view.tools["ferramenta-a"].pending[0].text, "Fazer A");
    assert_eq!(view.tools["ferramenta-b"].used_by, vec!["ferramenta-a"]);
    assert_eq!(view.orphans.len(), 1);
    assert_eq!(view.orphans[0].tool_id, "antiga");

    relink_orphan(ws.path(), "antiga", "nova").unwrap();
    let view = organization_view(ws.path(), &make_tools(&["ferramenta-a", "ferramenta-b", "nova"]));
    assert!(view.orphans.is_empty());
    assert!(view.tools["nova"].favorite);
    assert_eq!(view.tools["nova"].used_by, vec!["ferramenta-b"]);

    delete_collection(ws.path(), "estudos").unwrap();
    let view = organization_view(ws.path(), &valid);
    assert!(view.collections.is_empty());
    assert!(view.tools["ferramenta-a"].collections.is_empty());
}

#[test]
fn busca_encontra_tipo_link_notas_tags_pagina_e_docs() {
    let ws = setup_workspace();
    let tools_dir = ws.path().join("tools");
    create_tool(
        &tools_dir,
        "gerador-relatorios",
        "Gera relatórios financeiros",
        "# Guia\n\nContém documento especial de integração.",
    );
    let mut card = tool_card("skill-resumo", "Skill Resumo", ToolType::Skill);
    card.link = Some("https://github.com/exemplo/resumo-docs".into());
    card.notes = Some("Usa heurística rápida".into());
    card.tags = Some(vec!["documentação".into()]);
    let skill_tool = Tool::from_card(
        card,
        ws.path().to_path_buf(),
        ToolSource::External,
        true,
        vec![],
    );

    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let core = Core::open(CoreConfig {
            workspace_dir: ws.path().to_path_buf(),
            tools_dir: tools_dir.clone(),
            data_dir: ws.path().join("data"),
            official_tools_dir: None,
        })
        .await
        .unwrap();
        let mut tools = core.list_tools().await.unwrap().tools;
        tools.push(skill_tool);

        let by_type = search_catalog(ws.path(), &tools, "skill", false);
        assert!(by_type.iter().any(|h| h.tool_id == "skill-resumo"));

        let by_link = search_catalog(ws.path(), &tools, "resumo-docs", false);
        assert_eq!(by_link[0].tool_id, "skill-resumo");
        assert_eq!(by_link[0].field, "link");

        let by_note = search_catalog(ws.path(), &tools, "heuristica", false);
        assert_eq!(by_note[0].tool_id, "skill-resumo");
        assert!(by_note[0].snippet.as_deref().unwrap_or("").contains("heurística"));

        let by_tag = search_catalog(ws.path(), &tools, "documentacao", false);
        assert_eq!(by_tag[0].tool_id, "skill-resumo");
        assert_eq!(by_tag[0].origin, SearchOrigin::Tag);

        let by_docs = search_catalog(ws.path(), &tools, "documento especial", false);
        assert_eq!(by_docs[0].tool_id, "gerador-relatorios");
        assert_eq!(by_docs[0].origin, SearchOrigin::Docs);

        core.shutdown().await;
    });
}

#[test]
fn recentes_com_limite_e_filtro_de_arquivadas() {
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("jysnexus.db");
    {
        let store = Store::open(&db).unwrap();
        for i in 0..15 {
            store.mark_recent_tool(&format!("tool-{i:02}")).unwrap();
            std::thread::sleep(Duration::from_millis(2));
        }
        let list = store.list_recent_tools().unwrap();
        assert_eq!(list.len(), 12);
        assert_eq!(list[0].tool_id, "tool-14");
    }

    let ws = setup_workspace();
    create_tool(&ws.path().join("tools"), "ferramenta-a", "a", "# A");
    create_tool(&ws.path().join("tools"), "ferramenta-b", "b", "# B");
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let core = Core::open(CoreConfig {
            workspace_dir: ws.path().to_path_buf(),
            tools_dir: ws.path().join("tools"),
            data_dir: ws.path().join("data"),
            official_tools_dir: None,
        })
        .await
        .unwrap();
        core.list_tools().await.unwrap();
        core.mark_tool_opened("ferramenta-a").await.unwrap();
        core.mark_tool_opened("ferramenta-b").await.unwrap();
        core.update_tool_meta(
            "ferramenta-a",
            ToolOrgPatch {
                status: Some(ToolStatus::Archived),
                ..Default::default()
            },
        )
        .await
        .unwrap();
        let recent = core.recent_tools().await.unwrap();
        assert_eq!(recent.len(), 1);
        assert_eq!(recent[0].tool_id, "ferramenta-b");
        core.shutdown().await;
    });
}

#[test]
fn atalhos_externos_interpretam_argv_sem_shell() {
    let template = parse_shortcut_argv(r#"["editor", "--folder", "{path}"]"#).unwrap();
    let dir = std::path::Path::new("/tmp/ferramenta");
    assert_eq!(
        build_shortcut_argv(&template, dir),
        vec!["editor", "--folder", "/tmp/ferramenta"]
    );
    let tool_dir = tempfile::tempdir().unwrap();
    let err = resolve_shortcut_command(
        tool_dir.path(),
        &["programa-que-nao-existe-jysnexus".to_string()],
    )
    .unwrap_err();
    assert_eq!(err.code(), "program_not_found");
}

#[test]
fn watcher_do_arquivo_emite_evento_de_organizacao() {
    let ws = setup_workspace();
    let tools_dir = ws.path().join("tools");
    create_tool(&tools_dir, "ferramenta-a", "a", "# A");
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let core = Core::open(CoreConfig {
            workspace_dir: ws.path().to_path_buf(),
            tools_dir,
            data_dir: ws.path().join("data"),
            official_tools_dir: None,
        })
        .await
        .unwrap();
        core.list_tools().await.unwrap();
        let mut rx = core.subscribe();
        tokio::time::sleep(Duration::from_millis(300)).await;
        update_tool_meta(
            ws.path(),
            "ferramenta-a",
            &ToolOrgPatch {
                favorite: Some(true),
                ..Default::default()
            },
        )
        .unwrap();

        let mut saw_external = false;
        let deadline = tokio::time::Instant::now() + Duration::from_secs(5);
        while tokio::time::Instant::now() < deadline {
            match tokio::time::timeout(Duration::from_millis(300), rx.recv()).await {
                Ok(Ok(CoreEvent::OrganizationChanged { organization })) => {
                    if organization
                        .tools
                        .get("ferramenta-a")
                        .is_some_and(|t| t.favorite)
                    {
                        saw_external = true;
                        break;
                    }
                }
                Ok(Ok(_)) => continue,
                Ok(Err(_)) | Err(_) => continue,
            }
        }
        assert!(saw_external, "evento OrganizationChanged não chegou");
        core.shutdown().await;
    });
}
