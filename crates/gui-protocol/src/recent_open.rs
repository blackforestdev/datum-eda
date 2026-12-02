//! Session-only feedback for opening a remembered project in the main window.
use crate::{GlobalPreferencesAccessibleNode as Node, GlobalPreferencesAccessibleRole as Role};
use std::path::PathBuf;
use std::time::{Duration, Instant};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RecentOpenState {
    Opening {
        name: String,
        path: PathBuf,
        started: Instant,
        elapsed: Duration,
    },
    Failed {
        name: String,
        path: PathBuf,
        reason: String,
        missing: bool,
        back_focused: bool,
    },
}

impl RecentOpenState {
    pub const GRACE: Duration = Duration::from_millis(200);
    pub const SHOW_ELAPSED: Duration = Duration::from_secs(3);

    pub fn title(&self) -> String {
        match self {
            Self::Opening { name, .. } => format!("Opening {name}…"),
            Self::Failed {
                name,
                missing: true,
                ..
            } => format!("Can’t find {name}"),
            Self::Failed { name, .. } => format!("Couldn’t open {name}"),
        }
    }

    pub fn back_label(unopened: bool) -> &'static str {
        if unopened {
            "Back to Start"
        } else {
            "Back to Project"
        }
    }

    pub fn accessibility_nodes(&self, unopened: bool) -> Vec<Node> {
        let node = |id: &str, name: String, role, description, focused| Node {
            id: id.into(),
            name,
            role,
            description,
            value: None,
            available: true,
            focused,
        };
        match self {
            Self::Opening { elapsed, .. } if *elapsed < Self::GRACE => Vec::new(),
            Self::Opening { .. } => vec![node(
                "recent-open-status",
                self.title(),
                Role::Status,
                String::new(),
                false,
            )],
            Self::Failed {
                path,
                reason,
                missing,
                back_focused,
                ..
            } => {
                let mut nodes = vec![node(
                    "recent-open-error",
                    self.title(),
                    Role::Group,
                    format!("{}\n{reason}", path.display()),
                    false,
                )];
                if *missing {
                    nodes.push(node(
                        "recent-open-locate",
                        "Locate…".into(),
                        Role::Button,
                        String::new(),
                        !back_focused,
                    ));
                }
                nodes.push(node(
                    "recent-open-back",
                    Self::back_label(unopened).into(),
                    Role::Button,
                    String::new(),
                    *back_focused || !missing,
                ));
                nodes
            }
        }
    }
}
