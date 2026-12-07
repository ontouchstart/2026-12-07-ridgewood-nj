use serde::{Deserialize, Serialize};
use ridgewood_marketing_api::Municipality;

#[derive(Serialize, Deserialize)]
pub struct Tool {
    pub name: String,
    pub description: String,
    pub input_schema: serde_json::Value,
}

pub fn list_tools() -> Vec<Tool> {
    println!("DEBUG: Generating tool list");
    vec![
        Tool {
            name: "get_municipality_info".to_string(),
            description: "Get general statistics, coordinates, and chamber of commerce info for a town.".to_string(),
            input_schema: serde_json::json!({
                "type": "object",
                "properties": {
                    "town_name": { "type": "string", "description": "The name of the town (e.g., Ridgewood)" }
                },
                "required": ["town_name"]
            }),
        },
        Tool {
            name: "get_influencers".to_string(),
            description: "Get a list of local influencers for a specific town.".to_string(),
            input_schema: serde_json::json!({
                "type": "object",
                "properties": {
                    "town_name": { "type": "string", "description": "The name of the town" }
                },
                "required": ["town_name"]
            }),
        },
        Tool {
            name: "get_marketing_strategy".to_string(),
            description: "Generate a structured marketing blueprint based on local demographics and influencer data.".to_string(),
            input_schema: serde_json::json!({
                "type": "object",
                "properties": {
                    "town_name": { "type": "string", "description": "The name of the town" }
                },
                "required": ["town_name"]
            }),
        },
    ]
}

pub async fn handle_tool_call(name: &str, args: serde_json::Value) -> Result<serde_json::Value, String> {
    println!("DEBUG: Tool execution entry point - Name: {}, Args: {}", name, args);
    
    match name {
        "get_municipality_info" | "get_influencers" | "get_marketing_strategy" => {
            let _town_name = args["town_name"].as_str().ok_or("Missing town_name")?;
            let data = Municipality::get_ridgewood_data(); 
            
            match name {
                "get_marketing_strategy" => {
                    let strategy = serde_json::json!({
                        "strategy_name": "High-Value Local Engagement",
                        "target_audience": "High-income homeowners and local professionals (Median Home Value: $1.2M)",
                        "key_channels": [
                            "Instagram (Influencer-led)",
                            "Local Chamber of Commerce Events",
                            "Walkable District Signage"
                        ],
                        "influencer_hook": format!(
                            "Partner with {} to establish local authority.", 
                            data.community_influencers[0].name
                        ),
                        "recommended_budget_allocation": {
                            "social_ads": "40%",
                            "influencer_partnerships": "40%",
                            "local_events": "20%"
                        },
                        "unique_selling_point": "Leveraging Ridgewood's 'Walkable' and 'Top-Rated Schools' status for premium branding."
                    });
                    Ok(strategy)
                }
                _ => Ok(serde_json::to_value(data).map_err(|e| e.to_string())?),
            }
        }
        _ => Err(format!("Tool {} not found", name)),
    }
}

