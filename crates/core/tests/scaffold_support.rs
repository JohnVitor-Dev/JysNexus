#![allow(dead_code)]

use jysnexus_core::model::{ScaffoldSpec, ScaffoldTemplate, UserType};

pub fn spec(
    template: ScaffoldTemplate,
    id: &str,
    name: &str,
    description: &str,
    category: &str,
    users: &[UserType],
) -> ScaffoldSpec {
    ScaffoldSpec {
        template,
        id: id.to_string(),
        name: name.to_string(),
        description: description.to_string(),
        category: category.to_string(),
        users: users.to_vec(),
    }
}

pub fn valid_cli(id: &str) -> ScaffoldSpec {
    spec(
        ScaffoldTemplate::CliPython,
        id,
        "CLI de teste",
        "Descrição da CLI de teste",
        "testes",
        &[UserType::Human, UserType::Agent],
    )
}

pub fn valid_mcp(id: &str) -> ScaffoldSpec {
    spec(
        ScaffoldTemplate::McpPython,
        id,
        "MCP de teste",
        "Descrição do MCP de teste",
        "testes",
        &[UserType::Agent],
    )
}

pub fn valid_skill(id: &str) -> ScaffoldSpec {
    spec(
        ScaffoldTemplate::Skill,
        id,
        "Skill de teste",
        "Descrição da skill de teste",
        "testes",
        &[UserType::Agent],
    )
}

pub fn valid_app(id: &str) -> ScaffoldSpec {
    spec(
        ScaffoldTemplate::AppHtml,
        id,
        "App de teste",
        "Descrição do app de teste",
        "testes",
        &[UserType::Human],
    )
}
