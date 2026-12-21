//! The Rust port of `packages/adapters/src/providers/agent-cli/opencode/`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

use serde_json::{Map, Value};

/// OpenCode's own agent that runs the bot.
const AGENT: &str = "rakazo";

/// Every OpenCode tool denied, only the tool server's tools allowed.
fn permissions(tool_server: &str) -> Value {
    let mut map = Map::new();
    map.insert("*".to_string(), Value::from("deny"));
    map.insert(format!("{tool_server}_*"), Value::from("allow"));
    Value::Object(map)
}

/// Port of `openCodeConfig` (`packages/adapters/src/providers/agent-cli/opencode/opencode-agent.ts:23`).
pub fn open_code_config(
    instructions: String,
    tool_server: String,
) -> Result<serde_json::Value, String> {
    let mut agent = Map::new();
    agent.insert("mode".to_string(), Value::from("primary"));
    agent.insert("prompt".to_string(), Value::from(instructions));
    agent.insert("permission".to_string(), permissions(&tool_server));
    let mut agents = Map::new();
    agents.insert(AGENT.to_string(), Value::Object(agent));

    let mut config = Map::new();
    config.insert("permission".to_string(), permissions(&tool_server));
    config.insert("agent".to_string(), Value::Object(agents));
    config.insert("default_agent".to_string(), Value::from(AGENT));
    config.insert(
        "plugins".to_string(),
        Value::Array(vec![Value::from("-opencode.tool.skill")]),
    );
    config.insert("share".to_string(), Value::from("disabled"));
    config.insert("autoupdate".to_string(), Value::Bool(false));
    config.insert("snapshot".to_string(), Value::Bool(false));
    Ok(Value::Object(config))
}
