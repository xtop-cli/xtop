use super::model::{ActionsDocument, AddonAction, RawAction};

pub(super) fn parse(text: &str) -> Vec<AddonAction> {
    let Ok(document) = serde_json::from_str::<ActionsDocument>(text) else {
        return Vec::new();
    };
    document
        .actions
        .into_iter()
        .filter_map(|raw| match raw {
            RawAction::Name(name) if !name.trim().is_empty() => {
                let name = name.trim().to_string();
                Some(AddonAction {
                    name,
                    description: String::new(),
                    params: String::new(),
                })
            }
            RawAction::Detail {
                name,
                description,
                params,
            } if !name.trim().is_empty() => Some(AddonAction {
                name: name.trim().to_string(),
                description: description.unwrap_or_default(),
                params: params.unwrap_or_default(),
            }),
            _ => None,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_names_and_details() {
        let actions = parse(
            r#"{
                "id": "demo",
                "actions": [
                    "ping",
                    {"name": "summary", "description": "Show summary", "params": "{}"}
                ]
            }"#,
        );
        assert_eq!(actions.len(), 2);
        assert_eq!(actions[0].name, "ping");
        assert_eq!(actions[1].name, "summary");
        assert_eq!(actions[1].description, "Show summary");
        assert_eq!(actions[1].params, "{}");
    }

    #[test]
    fn ignores_blank_and_malformed_actions() {
        assert!(parse(r#"{"actions": ["", {"description": "no name"}]}"#).is_empty());
        assert!(parse("not json").is_empty());
    }
}
