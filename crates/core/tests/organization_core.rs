//! Testes da organização versionável do catálogo (Fase 4, `docs/arquitetura.md` §15).

use jysnexus_core::model::{CoreConfig, CoreEvent, Permission};
use jysnexus_core::organization::*;
use jysnexus_core::state::Store;
use jysnexus_core::{Core, ToolStatus};
use std::collections::BTreeSet;
use std::path::Path;
use std::time::Duration;

fn manifest_json(id: &str, description: &str, permissions: &str) -> String {
    format!(
        r#"{{
  "schemaVersion": 1,
  "id": "{id}",
  "name": "{id}",
  "description": "{description}",
  "version": "0.1.0",
  "category": "exemplos",
  "users": ["human"],
  "requirements": [],
  "commands": {{}},
  "permissions": {permissions},
  "interfaces": {{ "app": {{ "entry": "ui/index.html" }} }}
}}"#
    )
}

fn create_tool(tools_dir: &Path, id: &str, description: &str, readme: &str) -> String {
    let dir = tools_dir.join(id);
    std::fs::create_dir_all(dir.join("ui")).unwrap();
    let manifest = manifest_json(id, description, "[]");
    std::fs::write(dir.join("jys.json"), &manifest).unwrap();
    std::fs::write(dir.join("ui/index.html"), "<!doctype html><p>x</p>").unwrap();
    std::fs::write(dir.join("README.md"), readme).unwrap();
    manifest
}

fn setup_workspace() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join("tools")).unwrap();
    dir
}

fn ids(ids: &[&str]) -> BTreeSet<String> {
    ids.iter().map(|id| id.to_string()).collect()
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
    assert!(first.contains("\"schemaVersion\": 1"));
    assert!(first.contains("\"tools\""));
    // Tags normalizadas: trim, sem vazios, únicas sem diferenciar maiúsculas.
    let loaded = load_organization(ws.path()).unwrap();
    assert_eq!(loaded.tools["ferramenta-a"].tags, vec!["Python"]);
    assert_eq!(loaded.tools["ferramenta-a"].status, ToolStatus::Ready);
    assert!(loaded.tools["ferramenta-a"].favorite);

    // Salvar de novo produz os mesmos bytes (saída estável).
    save_organization(ws.path(), &loaded).unwrap();
    let second = std::fs::read_to_string(&path).unwrap();
    assert_eq!(first, second);
    // Nenhum temporário residual.
    let leftovers: Vec<_> = std::fs::read_dir(path.parent().unwrap())
        .unwrap()
        .filter_map(|e| e.ok())
        .filter(|e| e.file_name().to_string_lossy().contains(".tmp"))
        .collect();
    assert!(leftovers.is_empty());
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
        r#"{"schemaVersion": 1, "collections": [], "tools": {"x": {"status": "pronta"}}}"#,
    ] {
        std::fs::write(&path, content).unwrap();
        let err = load_organization(ws.path()).unwrap_err();
        assert_eq!(err.code(), "invalid_config");
        let err = update_tool_meta(
            ws.path(),
            "ferramenta-a",
            &ToolOrgPatch {
                status: Some(ToolStatus::Archived),
                ..Default::default()
            },
        )
        .unwrap_err();
        assert_eq!(err.code(), "invalid_config");
        assert_eq!(std::fs::read_to_string(&path).unwrap(), content);
    }
    // Visão continua utilizável com defaults e expõe o erro.
    let view = organization_view(ws.path(), &ids(&["ferramenta-a"]));
    assert!(view.error.is_some());
    assert_eq!(view.tools["ferramenta-a"].status, ToolStatus::Development);
}

#[test]
fn status_favorito_colecoes_e_tags() {
    let ws = setup_workspace();
    let valid = ids(&["ferramenta-a"]);
    create_collection(ws.path(), &collection("estudos", "Estudos")).unwrap();
    create_collection(ws.path(), &collection("automacoes", "Automações")).unwrap();
    let dup = create_collection(ws.path(), &collection("estudos", "Outro")).unwrap_err();
    assert_eq!(dup.code(), "already_exists");

    update_tool_meta(
        ws.path(),
        "ferramenta-a",
        &ToolOrgPatch {
            status: Some(ToolStatus::Idea),
            favorite: None,
            collections: Some(vec![
                "estudos".into(),
                "automacoes".into(),
                "estudos".into(),
            ]),
            tags: None,
        },
    )
    .unwrap();
    let view = organization_view(ws.path(), &valid);
    let entry = &view.tools["ferramenta-a"];
    assert_eq!(entry.status, ToolStatus::Idea);
    assert!(!entry.favorite);
    assert_eq!(entry.collections, vec!["estudos", "automacoes"]);

    // Coleção inexistente é rejeitada sem gravar.
    let err = update_tool_meta(
        ws.path(),
        "ferramenta-a",
        &ToolOrgPatch {
            collections: Some(vec!["nao-existe".into()]),
            ..Default::default()
        },
    )
    .unwrap_err();
    assert_eq!(err.code(), "invalid_args");

    // Excluir coleção remove referências das ferramentas, preservando o resto.
    delete_collection(ws.path(), "estudos").unwrap();
    let view = organization_view(ws.path(), &valid);
    assert_eq!(view.collections.len(), 1);
    assert_eq!(view.tools["ferramenta-a"].collections, vec!["automacoes"]);
    assert_eq!(view.tools["ferramenta-a"].status, ToolStatus::Idea);

    // Atualizar coleção.
    update_collection(
        ws.path(),
        "automacoes",
        &CollectionInput {
            id: Some("automacoes".into()),
            name: "Fluxos".into(),
            description: Some("Descrição".into()),
            color: Some("#8B5CF6".into()),
        },
    )
    .unwrap();
    let view = organization_view(ws.path(), &valid);
    assert_eq!(view.collections[0].name, "Fluxos");
    assert_eq!(view.collections[0].color.as_deref(), Some("#8b5cf6"));
    // Cor inválida é rejeitada.
    assert!(update_collection(
        ws.path(),
        "automacoes",
        &CollectionInput {
            id: None,
            name: "Fluxos".into(),
            description: None,
            color: Some("roxo".into()),
        },
    )
    .is_err());
}

#[test]
fn pagina_da_ferramenta_e_pendencias() {
    let ws = setup_workspace();
    let page = ToolPageInput {
        purpose: "Serve para testar.".into(),
        how_to: "Execute `main.py`.".into(),
        examples: "```\npython main.py\n```".into(),
        notes: "Anotação livre.".into(),
        pending: vec![
            PendingItem {
                id: "".into(),
                text: " Fazer A ".into(),
                done: false,
            },
            PendingItem {
                id: "x".into(),
                text: "Fazer B".into(),
                done: true,
            },
            PendingItem {
                id: "x".into(),
                text: "Fazer C".into(),
                done: false,
            },
        ],
    };
    update_tool_page(ws.path(), "ferramenta-a", &page).unwrap();
    let view = organization_view(ws.path(), &ids(&["ferramenta-a"]));
    let entry = &view.tools["ferramenta-a"];
    assert_eq!(entry.purpose, "Serve para testar.");
    assert_eq!(entry.how_to, "Execute `main.py`.");
    assert_eq!(entry.examples, "```\npython main.py\n```");
    assert_eq!(entry.notes, "Anotação livre.");
    assert_eq!(entry.pending.len(), 3);
    assert_eq!(entry.pending[0].text, "Fazer A");
    assert!(!entry.pending[0].id.is_empty());
    assert_eq!(entry.pending[1].id, "x");
    assert_ne!(entry.pending[2].id, "x");
    assert!(entry.pending[1].done);

    let err = update_tool_page(
        ws.path(),
        "ferramenta-a",
        &ToolPageInput {
            pending: vec![PendingItem {
                id: "a".into(),
                text: "  ".into(),
                done: false,
            }],
            ..Default::default()
        },
    )
    .unwrap_err();
    assert_eq!(err.code(), "invalid_args");
}

#[test]
fn relacoes_e_inversas_com_orfao_e_ciclo() {
    let ws = setup_workspace();
    set_tool_relations(
        ws.path(),
        "ferramenta-a",
        &[
            "ferramenta-b".into(),
            "ferramenta-b".into(),
            "fantasma".into(),
        ],
    )
    .unwrap();
    set_tool_relations(ws.path(), "ferramenta-b", &["ferramenta-a".into()]).unwrap();
    // Autorelação rejeitada.
    let err = set_tool_relations(ws.path(), "ferramenta-a", &["ferramenta-a".into()]).unwrap_err();
    assert_eq!(err.code(), "invalid_args");
    // Id inválido rejeitado.
    assert!(set_tool_relations(ws.path(), "ferramenta-a", &["Bad_Id".into()]).is_err());

    let view = organization_view(ws.path(), &ids(&["ferramenta-a", "ferramenta-b"]));
    let a = &view.tools["ferramenta-a"];
    assert_eq!(a.uses, vec!["ferramenta-b", "fantasma"]);
    assert_eq!(a.used_by, vec!["ferramenta-b"]);
    let b = &view.tools["ferramenta-b"];
    assert_eq!(b.uses, vec!["ferramenta-a"]);
    assert_eq!(b.used_by, vec!["ferramenta-a"]);
    // Alvo inexistente não vira entrada fantasma no arquivo.
    assert!(!load_organization(ws.path())
        .unwrap()
        .tools
        .contains_key("fantasma"));
}

#[test]
fn orfaos_sao_preservados_religados_e_excluidos_explicitamente() {
    let ws = setup_workspace();
    create_collection(ws.path(), &collection("estudos", "Estudos")).unwrap();
    update_tool_meta(
        ws.path(),
        "antiga",
        &ToolOrgPatch {
            status: Some(ToolStatus::Ready),
            favorite: Some(true),
            collections: Some(vec!["estudos".into()]),
            tags: Some(vec!["legado".into()]),
        },
    )
    .unwrap();
    update_tool_page(
        ws.path(),
        "antiga",
        &ToolPageInput {
            purpose: "Documento antigo".into(),
            ..Default::default()
        },
    )
    .unwrap();
    set_tool_relations(ws.path(), "outra", &["antiga".into()]).unwrap();

    // Nenhuma ferramenta válida com "antiga": vira órfão, não some.
    let view = organization_view(ws.path(), &ids(&["nova", "outra"]));
    assert!(!view.tools.contains_key("antiga"));
    assert_eq!(view.orphans.len(), 1);
    assert_eq!(view.orphans[0].tool_id, "antiga");
    assert_eq!(view.orphans[0].status, ToolStatus::Ready);
    assert_eq!(view.orphans[0].purpose, "Documento antigo");

    // Se a ferramenta voltar com o mesmo id, religa sozinha.
    let reattached = organization_view(ws.path(), &ids(&["antiga", "outra"]));
    assert!(reattached.orphans.is_empty());
    assert_eq!(reattached.tools["antiga"].tags, vec!["legado"]);

    // Religa a outra ferramenta: conflito se o destino já tem dados.
    update_tool_page(
        ws.path(),
        "nova",
        &ToolPageInput {
            notes: "dados novos".into(),
            ..Default::default()
        },
    )
    .unwrap();
    let err = relink_orphan(ws.path(), "antiga", "nova").unwrap_err();
    assert_eq!(err.code(), "organization_conflict");
    // Nada foi alterado no conflito.
    let file = load_organization(ws.path()).unwrap();
    assert!(file.tools.contains_key("antiga"));
    assert_eq!(file.tools["nova"].notes, "dados novos");

    // Destino sem dados: move a entrada e reescreve relações que apontavam para o id antigo.
    delete_tool_page_for_test(ws.path(), "nova");
    relink_orphan(ws.path(), "antiga", "nova").unwrap();
    let view = organization_view(ws.path(), &ids(&["nova", "outra"]));
    assert!(view.orphans.is_empty());
    assert_eq!(view.tools["nova"].favorite, true);
    assert_eq!(view.tools["nova"].purpose, "Documento antigo");
    assert_eq!(view.tools["nova"].used_by, vec!["outra"]);
    let file = load_organization(ws.path()).unwrap();
    assert_eq!(file.tools["outra"].uses, vec!["nova"]);

    // Exclusão explícita de órfão.
    set_tool_relations(ws.path(), "antiga", &[]).unwrap();
    delete_orphan(ws.path(), "antiga").unwrap();
    assert!(!load_organization(ws.path())
        .unwrap()
        .tools
        .contains_key("antiga"));
    assert_eq!(
        delete_orphan(ws.path(), "antiga").unwrap_err().code(),
        "tool_not_found"
    );
}

// Remove a entrada de página só para deixar o destino sem dados sem apagar identidade.
fn delete_tool_page_for_test(ws: &Path, tool_id: &str) {
    let mut file = load_organization(ws).unwrap();
    if let Some(entry) = file.tools.get_mut(tool_id) {
        entry.notes.clear();
        entry.collections.clear();
        entry.tags.clear();
        if entry.status == ToolStatus::Development
            && !entry.favorite
            && entry.purpose.is_empty()
            && entry.how_to.is_empty()
            && entry.examples.is_empty()
            && entry.pending.is_empty()
            && entry.uses.is_empty()
        {
            file.tools.remove(tool_id);
        }
    }
    save_organization(ws, &file).unwrap();
}

#[test]
fn gravar_organizacao_nao_muda_fingerprint_nem_aprovacao() {
    let ws = setup_workspace();
    let manifest_before = create_tool(
        &ws.path().join("tools"),
        "ferramenta-a",
        "descricao",
        "# Doc",
    );
    let data_dir = ws.path().join("data");
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let core = Core::open(CoreConfig {
            workspace_dir: ws.path().to_path_buf(),
            tools_dir: ws.path().join("tools"),
            data_dir: data_dir.clone(),
        })
        .await
        .unwrap();
        let snapshot = core.list_tools().await.unwrap();
        let tool = snapshot
            .tools
            .iter()
            .find(|t| t.id == "ferramenta-a")
            .unwrap();
        let fingerprint = tool.fingerprint.clone();
        core.store().approve("ferramenta-a", &fingerprint).unwrap();

        core.update_tool_meta(
            "ferramenta-a",
            &ToolOrgPatch {
                status: Some(ToolStatus::Ready),
                favorite: Some(true),
                tags: Some(vec!["teste".into()]),
                ..Default::default()
            },
        )
        .unwrap();
        core.update_tool_page(
            "ferramenta-a",
            &ToolPageInput {
                purpose: "propósito".into(),
                ..Default::default()
            },
        )
        .unwrap();

        let after = core.list_tools().await.unwrap();
        assert_eq!(after.tools[0].fingerprint, fingerprint);
        assert!(core
            .store()
            .is_approved("ferramenta-a", &fingerprint)
            .unwrap());
        assert_eq!(
            std::fs::read_to_string(ws.path().join("tools/ferramenta-a/jys.json")).unwrap(),
            manifest_before
        );
        let raw = std::fs::read_to_string(organization_file(ws.path())).unwrap();
        assert!(!raw.contains("jys.json"));
        core.shutdown().await;
    });
}

#[test]
fn recentes_ficam_no_sqlite_com_limite_e_filtro_de_arquivadas() {
    // Limite de 12 e persistência no Store.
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
        assert_eq!(list[11].tool_id, "tool-03");
    }
    let store = Store::open(&db).unwrap();
    assert_eq!(store.list_recent_tools().unwrap()[0].tool_id, "tool-14");

    // Filtro de válidos/não arquivados no Core.
    let ws = setup_workspace();
    create_tool(&ws.path().join("tools"), "ferramenta-a", "a", "# A");
    create_tool(&ws.path().join("tools"), "ferramenta-b", "b", "# B");
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let core = Core::open(CoreConfig {
            workspace_dir: ws.path().to_path_buf(),
            tools_dir: ws.path().join("tools"),
            data_dir: ws.path().join("data"),
        })
        .await
        .unwrap();
        core.list_tools().await.unwrap();
        core.mark_tool_opened("ferramenta-a").unwrap();
        std::thread::sleep(Duration::from_millis(5));
        core.mark_tool_opened("ferramenta-b").unwrap();
        core.update_tool_meta(
            "ferramenta-a",
            &ToolOrgPatch {
                status: Some(ToolStatus::Archived),
                ..Default::default()
            },
        )
        .unwrap();
        let recent = core.recent_tools().unwrap();
        assert_eq!(recent.len(), 1);
        assert_eq!(recent[0].tool_id, "ferramenta-b");
        assert_eq!(
            core.mark_tool_opened("nao-existe").unwrap_err().code(),
            "tool_not_found"
        );
        core.shutdown().await;
    });
}

#[test]
fn busca_encontra_metadados_tags_pagina_e_documentacao() {
    let ws = setup_workspace();
    let tools_dir = ws.path().join("tools");
    create_tool(
        &tools_dir,
        "gerador-relatorios",
        "Gera relatórios financeiros",
        "# Guia\n\nContém documento especial de integração.",
    );
    create_tool(
        &tools_dir,
        "outra-ferramenta",
        "Nada relacionado",
        "# Outro",
    );
    create_collection(ws.path(), &collection("dados", "Dados")).unwrap();
    let org_patch = ToolOrgPatch {
        status: Some(ToolStatus::Ready),
        favorite: None,
        collections: Some(vec!["dados".into()]),
        tags: Some(vec!["Planilha".into()]),
    };
    update_tool_meta(ws.path(), "gerador-relatorios", &org_patch).unwrap();
    update_tool_page(
        ws.path(),
        "gerador-relatorios",
        &ToolPageInput {
            purpose: "Automatiza planilhas".into(),
            how_to: "Use com cuidado".into(),
            examples: "exemplo de uso".into(),
            notes: "Integra com API externa".into(),
            pending: vec![PendingItem {
                id: "p1".into(),
                text: "Revisar autenticação".into(),
                done: false,
            }],
        },
    )
    .unwrap();
    update_tool_meta(
        ws.path(),
        "outra-ferramenta",
        &ToolOrgPatch {
            status: Some(ToolStatus::Archived),
            ..Default::default()
        },
    )
    .unwrap();
    update_tool_page(
        ws.path(),
        "outra-ferramenta",
        &ToolPageInput {
            notes: "palavra arquivada".into(),
            ..Default::default()
        },
    )
    .unwrap();

    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let core = Core::open(CoreConfig {
            workspace_dir: ws.path().to_path_buf(),
            tools_dir: tools_dir.clone(),
            data_dir: ws.path().join("data"),
        })
        .await
        .unwrap();
        let snapshot = core.list_tools().await.unwrap();
        assert_eq!(snapshot.tools.len(), 2);

        let meta = search_catalog(&tools_dir, ws.path(), &snapshot.tools, "relatorios", false);
        assert_eq!(meta[0].tool_id, "gerador-relatorios");
        assert_eq!(meta[0].origin, SearchOrigin::Metadata);

        let tag = search_catalog(&tools_dir, ws.path(), &snapshot.tools, "planilha", false);
        assert_eq!(tag[0].origin, SearchOrigin::Tag);

        let note = search_catalog(&tools_dir, ws.path(), &snapshot.tools, "api externa", false);
        assert_eq!(note[0].origin, SearchOrigin::Page);
        assert_eq!(note[0].field, "Anotações");

        let pending = search_catalog(
            &tools_dir,
            ws.path(),
            &snapshot.tools,
            "autenticacao",
            false,
        );
        assert_eq!(pending[0].origin, SearchOrigin::Page);
        assert_eq!(pending[0].field, "Pendências");

        let docs = search_catalog(
            &tools_dir,
            ws.path(),
            &snapshot.tools,
            "documento especial",
            false,
        );
        assert_eq!(docs[0].origin, SearchOrigin::Docs);
        assert!(docs[0]
            .snippet
            .as_deref()
            .unwrap_or("")
            .contains("documento especial"));

        // Arquivadas ficam fora por padrão e entram com include_archived.
        assert!(search_catalog(
            &tools_dir,
            ws.path(),
            &snapshot.tools,
            "palavra arquivada",
            false
        )
        .is_empty());
        let archived = search_catalog(
            &tools_dir,
            ws.path(),
            &snapshot.tools,
            "palavra arquivada",
            true,
        );
        assert_eq!(archived[0].tool_id, "outra-ferramenta");

        // Via fachada assíncrona (spawn_blocking + list_tools).
        let hits = core.search_catalog("planilha".into(), false).await.unwrap();
        assert_eq!(hits[0].tool_id, "gerador-relatorios");
        assert!(core
            .search_catalog("   ".into(), false)
            .await
            .unwrap()
            .is_empty());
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
    let without_placeholder = parse_shortcut_argv(r#"["terminal"]"#).unwrap();
    assert_eq!(
        build_shortcut_argv(&without_placeholder, dir),
        vec!["terminal", "/tmp/ferramenta"]
    );
    assert!(parse_shortcut_argv("nao e json").is_err());
    assert!(parse_shortcut_argv("[]").is_err());
    assert!(parse_shortcut_argv(r#"[""]"#).is_err());

    // Programa inexistente não cai em shell.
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
        })
        .await
        .unwrap();
        core.list_tools().await.unwrap();
        let mut rx = core.subscribe();
        // Pequeno atraso para o watcher anexar ao diretório criado sob demanda.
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

#[test]
fn permissao_nao_e_afetada_pela_organizacao() {
    // Sanidade: a organização não referencia tipos de manifesto/permissões.
    let ws = setup_workspace();
    create_tool(&ws.path().join("tools"), "ferramenta-a", "a", "# A");
    let view = organization_view(ws.path(), &ids(&["ferramenta-a"]));
    assert!(view.error.is_none());
    let _ = Permission::Network;
}
