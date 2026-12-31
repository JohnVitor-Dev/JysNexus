//! Testes do resolvedor de `cwd` e `argv[0]` (docs/arquitetura.md §5.1.1).

use jysnexus_core::execution::{resolve_argv_for_tool, resolve_cwd, resolve_tool_command};
use jysnexus_core::model::{Commands, Interfaces, Manifest, OsCommands, TargetOs, Tool, UserType};
use std::path::Path;

fn python_name() -> &'static str {
    if cfg!(windows) {
        "python"
    } else {
        "python3"
    }
}

fn make_tool(
    dir: &Path,
    id: &str,
    argv: Vec<String>,
    mcp_argv: Option<Vec<String>>,
    cwd: &str,
) -> Tool {
    let os_commands = OsCommands {
        run: Some(argv),
        mcp: mcp_argv,
        cwd: Some(cwd.to_string()),
    };
    let commands = Commands {
        windows: Some(os_commands.clone()),
        linux: Some(os_commands),
    };
    let interfaces = Interfaces::default();
    let manifest = Manifest {
        schema_version: 1,
        id: id.to_string(),
        name: id.to_string(),
        description: "teste".to_string(),
        version: "0.1.0".to_string(),
        category: "testes".to_string(),
        users: vec![UserType::Human],
        requirements: vec![],
        commands: commands.clone(),
        permissions: vec![],
        interfaces: interfaces.clone(),
    };
    Tool {
        id: id.to_string(),
        name: id.to_string(),
        description: "teste".to_string(),
        version: "0.1.0".to_string(),
        category: "testes".to_string(),
        users: vec![UserType::Human],
        requirements: vec![],
        commands,
        permissions: vec![],
        interfaces,
        manifest,
        dir: dir.to_path_buf(),
        fingerprint: "fp-teste".to_string(),
        warnings: vec![],
    }
}

fn s(value: &str) -> String {
    value.to_string()
}

#[test]
fn cwd_resolve_dot_subdir_e_rejeita_invalidos() {
    let tmp = tempfile::tempdir().unwrap();
    let tool_dir = tmp.path().join("tool");
    std::fs::create_dir_all(tool_dir.join("sub")).unwrap();
    std::fs::write(tool_dir.join("arquivo.txt"), b"x").unwrap();
    let base = dunce::canonicalize(&tool_dir).unwrap();

    assert_eq!(resolve_cwd(&tool_dir, ".").unwrap(), base);
    assert_eq!(
        resolve_cwd(&tool_dir, "sub").unwrap(),
        dunce::canonicalize(tool_dir.join("sub")).unwrap()
    );

    for invalid in [
        "",
        "..",
        "../fora",
        "sub/../sub",
        "sub/./x",
        "/abs",
        "a\\b",
        "C:/x",
        "sub//x",
    ] {
        let err = resolve_cwd(&tool_dir, invalid).unwrap_err();
        assert_eq!(err.code(), "cwd_invalid", "cwd={invalid:?}");
    }
    assert_eq!(
        resolve_cwd(&tool_dir, "nao-existe").unwrap_err().code(),
        "cwd_invalid"
    );
    assert_eq!(
        resolve_cwd(&tool_dir, "arquivo.txt").unwrap_err().code(),
        "cwd_invalid"
    );
}

#[cfg(windows)]
mod windows {
    use super::*;

    fn touch_exe(dir: &Path, rel: &str) {
        let path = dir.join(rel);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).unwrap();
        }
        std::fs::write(path, b"MZ-fake").unwrap();
    }

    #[test]
    fn relativo_encontra_exe_com_e_sem_extensao() {
        let tmp = tempfile::tempdir().unwrap();
        let tool_dir = tmp.path().join("tool");
        std::fs::create_dir_all(&tool_dir).unwrap();
        touch_exe(&tool_dir, "bin/app.exe");
        touch_exe(&tool_dir, "bin/app2.com");
        touch_exe(&tool_dir, "bin/explicito.exe");
        let base = dunce::canonicalize(&tool_dir).unwrap();

        let cmd =
            resolve_argv_for_tool(&tool_dir, &[s("bin/app"), s("--flag"), s("a b")], ".").unwrap();
        assert!(Path::new(&cmd.program).is_absolute());
        assert!(cmd.program.to_ascii_lowercase().ends_with("bin\\app.exe"));
        assert!(Path::new(&cmd.program).starts_with(&base));
        assert_eq!(cmd.args, vec![s("--flag"), s("a b")]);
        assert_eq!(cmd.cwd, base.to_string_lossy());

        let cmd = resolve_argv_for_tool(&tool_dir, &[s("bin/app2")], ".").unwrap();
        assert!(cmd.program.to_ascii_lowercase().ends_with("bin\\app2.com"));

        let cmd = resolve_argv_for_tool(&tool_dir, &[s("bin\\explicito.exe")], ".").unwrap();
        assert!(cmd
            .program
            .to_ascii_lowercase()
            .ends_with("bin\\explicito.exe"));
    }

    #[test]
    fn relativo_usa_cwd_resolvido() {
        let tmp = tempfile::tempdir().unwrap();
        let tool_dir = tmp.path().join("tool");
        std::fs::create_dir_all(tool_dir.join("dist/bin")).unwrap();
        std::fs::create_dir_all(tool_dir.join("dist")).unwrap();
        touch_exe(&tool_dir, "dist/bin/app.exe");
        touch_exe(&tool_dir, "dist/self.exe");

        let cmd = resolve_argv_for_tool(&tool_dir, &[s("bin/app")], "dist").unwrap();
        assert!(cmd
            .program
            .to_ascii_lowercase()
            .ends_with("dist\\bin\\app.exe"));
        assert!(cmd.cwd.to_ascii_lowercase().ends_with("\\dist"));

        // bin/app com cwd "dist" NÃO procura em tool/bin.
        let err = resolve_argv_for_tool(&tool_dir, &[s("self")], ".").unwrap_err();
        assert_eq!(err.code(), "program_not_found");

        let cmd = resolve_argv_for_tool(&tool_dir, &[s("./self")], "dist").unwrap();
        assert!(cmd.program.to_ascii_lowercase().ends_with("dist\\self.exe"));
    }

    #[test]
    fn rejeita_bat_cmd_sem_extensao_e_escapes() {
        let tmp = tempfile::tempdir().unwrap();
        let tool_dir = tmp.path().join("tool");
        std::fs::create_dir_all(&tool_dir).unwrap();
        touch_exe(&tool_dir, "bin/run.bat");
        touch_exe(&tool_dir, "bin/run.cmd");
        touch_exe(&tool_dir, "bin/sem_extensao");
        std::fs::write(tmp.path().join("fora.exe"), b"MZ").unwrap();

        for program in ["bin/run.bat", "bin/run.cmd", "bin/sem_extensao"] {
            let err = resolve_argv_for_tool(&tool_dir, &[s(program)], ".").unwrap_err();
            assert_eq!(err.code(), "program_not_executable", "program={program}");
        }
        for program in [
            "../fora",
            "../fora.exe",
            "bin/../../fora",
            "../nao-existe.exe",
        ] {
            let err = resolve_argv_for_tool(&tool_dir, &[s(program)], ".").unwrap_err();
            assert_eq!(err.code(), "program_escapes_tool", "program={program}");
        }
        let err = resolve_argv_for_tool(&tool_dir, &[s("bin/nao-existe")], ".").unwrap_err();
        assert_eq!(err.code(), "program_not_found");
    }

    #[test]
    fn simples_so_via_path_e_nunca_pelo_cwd() {
        let tmp = tempfile::tempdir().unwrap();
        let tool_dir = tmp.path().join("tool");
        std::fs::create_dir_all(&tool_dir).unwrap();
        // Existe na pasta da ferramenta, mas não no PATH.
        touch_exe(&tool_dir, "somente-aqui-xyz.exe");

        let err = resolve_argv_for_tool(&tool_dir, &[s("somente-aqui-xyz")], ".").unwrap_err();
        assert_eq!(err.code(), "program_not_found");

        let cmd = resolve_argv_for_tool(&tool_dir, &[s("python")], ".").unwrap();
        assert!(Path::new(&cmd.program).is_absolute());
        assert!(cmd.program.to_ascii_lowercase().ends_with("python.exe"));
        assert!(Path::new(&cmd.program).is_file());

        let err = resolve_argv_for_tool(&tool_dir, &[s("jys-nao-existe-999")], ".").unwrap_err();
        assert_eq!(err.code(), "program_not_found");
    }

    #[test]
    fn absoluto_com_verificacao_de_executavel() {
        let tmp = tempfile::tempdir().unwrap();
        let tool_dir = tmp.path().join("tool");
        std::fs::create_dir_all(&tool_dir).unwrap();
        touch_exe(&tool_dir, "bin/app.exe");
        touch_exe(&tool_dir, "bin/x.bat");

        let abs = dunce::canonicalize(tool_dir.join("bin/app.exe")).unwrap();
        let cmd =
            resolve_argv_for_tool(&tool_dir, &[abs.to_string_lossy().into_owned()], ".").unwrap();
        assert_eq!(cmd.program, abs.to_string_lossy());

        let bat = dunce::canonicalize(tool_dir.join("bin/x.bat")).unwrap();
        let err = resolve_argv_for_tool(&tool_dir, &[bat.to_string_lossy().into_owned()], ".")
            .unwrap_err();
        assert_eq!(err.code(), "program_not_executable");

        let missing = tmp.path().join("nao_existe.exe");
        let err = resolve_argv_for_tool(&tool_dir, &[missing.to_string_lossy().into_owned()], ".")
            .unwrap_err();
        assert_eq!(err.code(), "program_not_found");
    }
}

#[cfg(unix)]
mod unix {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    fn write_file(dir: &Path, rel: &str, mode: u32) {
        let path = dir.join(rel);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).unwrap();
        }
        std::fs::write(&path, b"#!/bin/sh\necho oi\n").unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(mode)).unwrap();
    }

    #[test]
    fn relativo_exige_arquivo_regular_com_bit_x_e_confina() {
        let tmp = tempfile::tempdir().unwrap();
        let tool_dir = tmp.path().join("tool");
        std::fs::create_dir_all(&tool_dir).unwrap();
        write_file(&tool_dir, "bin/app", 0o755);
        write_file(&tool_dir, "bin/sem_x", 0o644);
        write_file(tmp.path(), "fora", 0o755);
        let base = dunce::canonicalize(&tool_dir).unwrap();

        let cmd = resolve_argv_for_tool(&tool_dir, &[s("bin/app"), s("arg")], ".").unwrap();
        assert_eq!(
            cmd.program,
            dunce::canonicalize(tool_dir.join("bin/app"))
                .unwrap()
                .to_string_lossy()
        );
        assert_eq!(cmd.args, vec![s("arg")]);
        assert_eq!(cmd.cwd, base.to_string_lossy());

        let err = resolve_argv_for_tool(&tool_dir, &[s("bin/sem_x")], ".").unwrap_err();
        assert_eq!(err.code(), "program_not_executable");

        let err = resolve_argv_for_tool(&tool_dir, &[s("bin/missing")], ".").unwrap_err();
        assert_eq!(err.code(), "program_not_found");

        for p in ["../fora", "bin/../../fora", "../nao-existe"] {
            let err = resolve_argv_for_tool(&tool_dir, &[s(p)], ".").unwrap_err();
            assert_eq!(err.code(), "program_escapes_tool", "p={p}");
        }
    }

    #[test]
    fn relativo_usa_cwd_e_simples_so_path() {
        let tmp = tempfile::tempdir().unwrap();
        let tool_dir = tmp.path().join("tool");
        std::fs::create_dir_all(tool_dir.join("dist/bin")).unwrap();
        write_file(&tool_dir, "dist/bin/app", 0o755);
        write_file(&tool_dir, "apenas_aqui", 0o755);

        let cmd = resolve_argv_for_tool(&tool_dir, &[s("bin/app")], "dist").unwrap();
        assert_eq!(
            cmd.program,
            dunce::canonicalize(tool_dir.join("dist/bin/app"))
                .unwrap()
                .to_string_lossy()
        );

        let err = resolve_argv_for_tool(&tool_dir, &[s("apenas_aqui")], ".").unwrap_err();
        assert_eq!(err.code(), "program_not_found");

        let cmd = resolve_argv_for_tool(&tool_dir, &[s("sh")], ".").unwrap();
        assert!(Path::new(&cmd.program).is_absolute());
    }

    #[test]
    fn absoluto_exige_bit_x() {
        let tmp = tempfile::tempdir().unwrap();
        let tool_dir = tmp.path().join("tool");
        std::fs::create_dir_all(&tool_dir).unwrap();
        write_file(&tool_dir, "bin/ok", 0o755);
        write_file(&tool_dir, "bin/nope", 0o644);

        let ok = tool_dir.join("bin/ok");
        let cmd =
            resolve_argv_for_tool(&tool_dir, &[ok.to_string_lossy().into_owned()], ".").unwrap();
        assert_eq!(cmd.program, ok.to_string_lossy());

        let nope = tool_dir.join("bin/nope");
        let err = resolve_argv_for_tool(&tool_dir, &[nope.to_string_lossy().into_owned()], ".")
            .unwrap_err();
        assert_eq!(err.code(), "program_not_executable");

        let missing = tool_dir.join("bin/missing");
        let err = resolve_argv_for_tool(&tool_dir, &[missing.to_string_lossy().into_owned()], ".")
            .unwrap_err();
        assert_eq!(err.code(), "program_not_found");
    }
}

#[test]
fn resolve_tool_command_usa_comando_do_so_e_mcp_override() {
    let tmp = tempfile::tempdir().unwrap();
    let tool_dir = tmp.path().join("tool");
    std::fs::create_dir_all(&tool_dir).unwrap();
    std::fs::write(tool_dir.join("main.py"), b"print('ok')").unwrap();
    std::fs::write(tool_dir.join("server.py"), b"print('mcp')").unwrap();

    let tool = make_tool(
        &tool_dir,
        "teste",
        vec![s(python_name()), s("main.py")],
        Some(vec![s(python_name()), s("server.py")]),
        ".",
    );
    let run = resolve_tool_command(&tool, false).unwrap();
    assert_eq!(run.args, vec![s("main.py")]);
    assert!(run.program.to_lowercase().contains("python"));
    let mcp = resolve_tool_command(&tool, true).unwrap();
    assert_eq!(mcp.args, vec![s("server.py")]);

    // Sem `mcp`, usa `run` como fallback.
    let tool_sem_mcp = make_tool(
        &tool_dir,
        "teste2",
        vec![s(python_name()), s("main.py")],
        None,
        ".",
    );
    let mcp_fallback = resolve_tool_command(&tool_sem_mcp, true).unwrap();
    assert_eq!(mcp_fallback.args, vec![s("main.py")]);

    // Sem comando para o SO atual.
    let mut sem_comando = make_tool(
        &tool_dir,
        "teste3",
        vec![s(python_name()), s("main.py")],
        None,
        ".",
    );
    sem_comando.commands = Commands::default();
    let err = resolve_tool_command(&sem_comando, false).unwrap_err();
    assert_eq!(err.code(), "unsupported_os");
    let _ = TargetOs::current();
}
