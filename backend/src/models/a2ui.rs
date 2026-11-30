use std::collections::HashSet;

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

pub const A2UI_VERSION: &str = "1.0";
pub const BRAINSPROUT_CATALOG_ID: &str = "https://brainsprout.app/a2ui/catalog/v1";

pub const ALLOWED_COMPONENTS: &[&str] = &[
    "Column",
    "Row",
    "Card",
    "Text",
    "Badge",
    "Divider",
    "List",
    "Button",
    "Callout",
    "Steps",
    "Compare",
    "Flashcard",
    "Reveal",
    "MiniQuiz",
    "CodeBlock",
    "ActionChips",
];

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateSurfacePayload {
    pub surface_id: String,
    pub catalog_id: String,
    pub root_id: String,
    pub data_model: Value,
    pub components: Vec<Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateComponentsPayload {
    pub surface_id: String,
    pub components: Vec<Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateDataModelPayload {
    pub surface_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    pub value: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeleteSurfacePayload {
    pub surface_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct A2uiMessage {
    pub version: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub create_surface: Option<CreateSurfacePayload>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub update_components: Option<UpdateComponentsPayload>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub update_data_model: Option<UpdateDataModelPayload>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delete_surface: Option<DeleteSurfacePayload>,
}

impl A2uiMessage {
    pub fn create_surface(
        surface_id: String,
        root_id: String,
        data_model: Value,
        components: Vec<Value>,
    ) -> Self {
        Self {
            version: A2UI_VERSION.to_string(),
            create_surface: Some(CreateSurfacePayload {
                surface_id,
                catalog_id: BRAINSPROUT_CATALOG_ID.to_string(),
                root_id,
                data_model,
                components,
            }),
            update_components: None,
            update_data_model: None,
            delete_surface: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct A2uiUserAction {
    pub name: String,
    #[serde(alias = "surface_id")]
    pub surface_id: String,
    #[serde(alias = "source_component_id")]
    pub source_component_id: String,
    #[serde(default)]
    pub context: Value,
}

fn default_empty_obj() -> Value {
    json!({})
}

#[derive(Debug, Clone, Deserialize)]
pub struct LevelCorrectionProposal {
    #[serde(default)]
    pub target_kind: String, // "exercise" | "concept_card"
    #[serde(default)]
    pub target_id: Option<String>,
    #[serde(default)]
    pub target_index: Option<usize>,
    #[serde(default)]
    pub reason: String,
    pub updated_item: Value,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LlmA2uiResponse {
    #[serde(default)]
    pub plain_summary: String,
    #[serde(default, alias = "rootId")]
    pub root_id: Option<String>,
    #[serde(default = "default_empty_obj", alias = "dataModel")]
    pub data_model: Value,
    #[serde(default)]
    pub components: Vec<Value>,
    #[serde(default)]
    pub level_correction: Option<LevelCorrectionProposal>,
}

pub fn fallback_text_surface(text: &str, surface_id: String) -> Vec<A2uiMessage> {
    let trimmed = text.trim();
    let display_text = if trimmed.is_empty() {
        "I'm ready to help clarify this topic! Ask me anything about this stage."
    } else {
        trimmed
    };

    let components = vec![
        json!({
            "id": "root",
            "component": "Column",
            "gap": "md",
            "children": ["body-1"]
        }),
        json!({
            "id": "body-1",
            "component": "Text",
            "text": display_text,
            "variant": "body"
        }),
    ];

    vec![A2uiMessage::create_surface(
        surface_id,
        "root".to_string(),
        json!({}),
        components,
    )]
}

fn collect_referenced_ids(components: &[Value]) -> HashSet<String> {
    let mut referenced = HashSet::new();
    for comp in components {
        if let Some(child) = comp.get("child").and_then(|v| v.as_str()) {
            referenced.insert(child.to_string());
        }
        if let Some(children) = comp.get("children").and_then(|v| v.as_array()) {
            for item in children {
                if let Some(s) = item.as_str() {
                    referenced.insert(s.to_string());
                }
            }
        }
    }
    referenced
}

fn extract_summary_from_components(components: &[Value]) -> String {
    for comp in components {
        if let Some(text) = comp.get("text").and_then(|v| v.as_str()) {
            let trimmed = text.trim();
            if !trimmed.is_empty() {
                return trimmed.chars().take(280).collect();
            }
        }
        if let Some(body) = comp.get("body").and_then(|v| v.as_str()) {
            let trimmed = body.trim();
            if !trimmed.is_empty() {
                return trimmed.chars().take(280).collect();
            }
        }
        if let Some(question) = comp.get("question").and_then(|v| v.as_str()) {
            let trimmed = question.trim();
            if !trimmed.is_empty() {
                return trimmed.chars().take(280).collect();
            }
        }
    }
    "Interactive explanation ready.".to_string()
}

pub fn build_validated_surface(
    raw: LlmA2uiResponse,
    surface_id: String,
) -> (String, Vec<A2uiMessage>) {
    let allowed: HashSet<&str> = ALLOWED_COMPONENTS.iter().copied().collect();
    let mut seen_ids = HashSet::new();
    let mut components = Vec::new();
    let mut ordered_ids = Vec::new();

    for comp in raw.components {
        let Some(obj) = comp.as_object() else {
            continue;
        };
        let Some(id) = obj.get("id").and_then(|v| v.as_str()).map(str::trim) else {
            continue;
        };
        if id.is_empty() {
            continue;
        }
        let Some(kind) = obj.get("component").and_then(|v| v.as_str()) else {
            continue;
        };
        if !allowed.contains(kind) {
            continue;
        }
        if seen_ids.insert(id.to_string()) {
            ordered_ids.push(id.to_string());
            components.push(comp);
        }
    }

    if components.is_empty() {
        let summary = if raw.plain_summary.trim().is_empty() {
            "I'm here to help! Feel free to ask a follow-up question.".to_string()
        } else {
            raw.plain_summary.trim().to_string()
        };
        let msgs = fallback_text_surface(&summary, surface_id);
        return (summary, msgs);
    }

    let requested_root = raw
        .root_id
        .as_deref()
        .map(str::trim)
        .filter(|id| !id.is_empty() && seen_ids.contains(*id))
        .map(str::to_string);

    let root_id = if let Some(r) = requested_root {
        r
    } else if seen_ids.contains("root") {
        "root".to_string()
    } else if components.len() == 1 {
        ordered_ids[0].clone()
    } else {
        let referenced = collect_referenced_ids(&components);
        let top_level: Vec<String> = ordered_ids
            .iter()
            .filter(|id| !referenced.contains(*id))
            .cloned()
            .collect();
        let children = if top_level.is_empty() {
            ordered_ids.clone()
        } else {
            top_level
        };

        let synthetic_id = if seen_ids.contains("root") {
            "a2ui-root".to_string()
        } else {
            "root".to_string()
        };
        components.insert(
            0,
            json!({
                "id": synthetic_id,
                "component": "Column",
                "gap": "md",
                "children": children,
            }),
        );
        synthetic_id
    };

    let data_model = if raw.data_model.is_object() {
        raw.data_model
    } else {
        json!({})
    };

    let plain_summary = if raw.plain_summary.trim().is_empty() {
        extract_summary_from_components(&components)
    } else {
        raw.plain_summary.trim().to_string()
    };

    let msg = A2uiMessage::create_surface(surface_id, root_id, data_model, components);
    (plain_summary, vec![msg])
}

/// Appends a Callout component to the root container of the first createSurface message.
pub fn append_callout_to_surface(
    messages: &mut [A2uiMessage],
    id: &str,
    title: &str,
    body: &str,
    tone: &str,
) {
    let Some(first) = messages.first_mut() else {
        return;
    };
    let Some(cs) = first.create_surface.as_mut() else {
        return;
    };
    let root_id = cs.root_id.clone();
    let callout_id = if cs.components.iter().any(|c| c.get("id").and_then(|v| v.as_str()) == Some(id)) {
        format!("{id}-{}", cs.components.len())
    } else {
        id.to_string()
    };

    cs.components.push(json!({
        "id": callout_id,
        "component": "Callout",
        "title": title,
        "body": body,
        "tone": tone,
    }));

    if let Some(root_comp) = cs
        .components
        .iter_mut()
        .find(|c| c.get("id").and_then(|v| v.as_str()) == Some(root_id.as_str()))
    {
        if let Some(children) = root_comp.get_mut("children").and_then(|v| v.as_array_mut()) {
            children.push(json!(callout_id));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filters_unknown_components_and_preserves_valid_ones() {
        let raw = LlmA2uiResponse {
            plain_summary: "Summary".to_string(),
            root_id: Some("root".to_string()),
            data_model: json!({"note": "ok"}),
            components: vec![
                json!({"id": "root", "component": "Column", "children": ["t1", "bad"]}),
                json!({"id": "t1", "component": "Text", "text": "Hello", "variant": "body"}),
                json!({"id": "bad", "component": "ScriptTag", "code": "alert(1)"}),
            ],
            level_correction: None,
        };

        let (summary, msgs) = build_validated_surface(raw, "surf-1".to_string());
        assert_eq!(summary, "Summary");
        assert_eq!(msgs.len(), 1);
        let cs = msgs[0].create_surface.as_ref().unwrap();
        assert_eq!(cs.root_id, "root");
        assert_eq!(cs.components.len(), 2);
    }

    #[test]
    fn wraps_multiple_top_level_components_when_root_missing() {
        let raw = LlmA2uiResponse {
            plain_summary: "".to_string(),
            root_id: None,
            data_model: json!(null),
            components: vec![
                json!({"id": "c1", "component": "Callout", "title": "Tip", "body": "Think of ownership like a single key.", "tone": "tip"}),
                json!({"id": "f1", "component": "Flashcard", "front": "Move", "back": "Transfers ownership"}),
            ],
            level_correction: None,
        };

        let (summary, msgs) = build_validated_surface(raw, "surf-2".to_string());
        assert!(summary.contains("Think of ownership"));
        let cs = msgs[0].create_surface.as_ref().unwrap();
        assert_eq!(cs.root_id, "root");
        assert_eq!(cs.components.len(), 3);
        assert_eq!(cs.components[0]["component"], "Column");
        assert_eq!(cs.components[0]["children"], json!(["c1", "f1"]));
        assert!(cs.data_model.is_object());
    }

    #[test]
    fn creates_fallback_surface_when_components_empty() {
        let raw = LlmA2uiResponse {
            plain_summary: "Fallback explanation text".to_string(),
            root_id: None,
            data_model: json!({}),
            components: vec![json!({"id": "x", "component": "InvalidWidget"})],
            level_correction: None,
        };

        let (summary, msgs) = build_validated_surface(raw, "surf-3".to_string());
        assert_eq!(summary, "Fallback explanation text");
        let cs = msgs[0].create_surface.as_ref().unwrap();
        assert_eq!(cs.root_id, "root");
        assert_eq!(cs.components.len(), 2);
        assert_eq!(cs.components[1]["text"], "Fallback explanation text");
    }
}
