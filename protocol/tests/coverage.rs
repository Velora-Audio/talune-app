use std::path::{Path, PathBuf};

use talune_protocol::{events, methods, Message};

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures")
}

fn read_fixture(path: &Path) -> serde_json::Value {
    let text = std::fs::read_to_string(path).unwrap();
    serde_json::from_str(&text).unwrap()
}

#[test]
fn every_method_has_request_and_response_fixture() {
    for method in methods::ALL {
        for directory in ["requests", "responses"] {
            let path = fixtures().join(directory).join(format!("{method}.json"));
            assert!(path.exists(), "fixture ausente: {}", path.display());
            let value = read_fixture(&path);
            assert_eq!(
                value["method"],
                *method,
                "método errado em {}",
                path.display()
            );
        }
    }
}

#[test]
fn every_response_fixture_has_one_outcome() {
    for method in methods::ALL {
        let path = fixtures().join("responses").join(format!("{method}.json"));
        let Message::Response(response) = Message::parse(&read_text(&path)).unwrap() else {
            panic!("fixture não é resposta: {}", path.display());
        };
        assert_eq!(response.method.as_deref(), Some(*method));
        assert!(
            response.is_valid(),
            "resposta inválida em {}",
            path.display()
        );
    }
}

fn read_text(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap()
}

#[test]
fn every_event_has_fixture() {
    for event in events::ALL {
        let path = fixtures().join("events").join(format!("{event}.json"));
        assert!(path.exists(), "fixture ausente: {}", path.display());
        let value = read_fixture(&path);
        assert_eq!(
            value["method"],
            *event,
            "evento errado em {}",
            path.display()
        );
        let Message::Event(parsed) = Message::parse(&read_text(&path)).unwrap() else {
            panic!("fixture não é evento: {}", path.display());
        };
        assert!(parsed.seq.is_some(), "evento sem seq em {}", path.display());
    }
}

fn collect_json(directory: &Path, paths: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(directory).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            collect_json(&path, paths);
        } else if path
            .extension()
            .is_some_and(|extension| extension == "json")
        {
            paths.push(path);
        }
    }
}

#[test]
fn fixture_tree_roundtrips() {
    let mut paths = Vec::new();
    collect_json(&fixtures(), &mut paths);
    paths.sort();
    assert!(!paths.is_empty());
    for path in paths {
        let message = Message::parse(&read_text(&path))
            .unwrap_or_else(|error| panic!("{}: {}", path.display(), error.message));
        let line = message.to_line().unwrap();
        let decoded = Message::parse(&line).unwrap();
        assert_eq!(message, decoded, "roundtrip falhou em {}", path.display());
    }
}
