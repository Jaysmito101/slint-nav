use slint::{ComponentHandle, Weak};
use crate::{slint_bridge::{self, AppWindow}};

use super::nav_types::NavURI;

pub trait NavEventHandler {
    fn on_navigate(&self, _target_uri: &NavURI, _ui: &slint_bridge::AppWindow) {}
    fn on_leave(&self, _current_uri: &NavURI, _ui: &slint_bridge::AppWindow) {}
    fn on_enter(&self, _target_uri: &NavURI, _ui: &slint_bridge::AppWindow) {}
    fn on_self_change(&self, _target_uri: &NavURI, _ui: &slint_bridge::AppWindow) {}
    fn allow_navigate(&self, _target_uri: &NavURI, _ui: &slint_bridge::AppWindow) -> bool {
        true
    }
}

pub enum NavDirection {
    Forward,
    Back,
    GoForward,
}

pub struct NavHistory {
    pub current_uri: NavURI,
    pub history_back: Vec<NavURI>,
    pub history_forward: Vec<NavURI>,
}

impl NavHistory {
    pub fn new(current_uri: NavURI) -> Self {
        Self {
            current_uri,
            history_back: Vec::new(),
            history_forward: Vec::new(),
        }
    }

}

pub struct NavHelper;

impl NavHelper {
    pub fn navigate(ui: Weak<AppWindow>, helper: Box<dyn NavEventHandler>, history: &mut NavHistory, target_uri: NavURI, direction: NavDirection) -> bool {
        println!("Current URI: {:?}, Target URI: {:?}", history.current_uri, target_uri);
        let Some(ui) = ui.upgrade() else {
            eprintln!("NavService: UI not available for navigation");
            return false;
        };

        if history.current_uri.id() == target_uri.id() {
            helper.on_self_change(&target_uri, &ui);
            history.current_uri = target_uri;
            return true;
        }

        let allowed = helper.allow_navigate(&target_uri, &ui);

        if !allowed {
            return false;
        }

        helper.on_navigate(&target_uri, &ui);

        helper.on_leave(&history.current_uri, &ui);

        match direction {
            NavDirection::Forward => {
                history.history_back.push(history.current_uri.clone());
                history.history_forward.clear();
            }
            NavDirection::Back => {
                history.history_forward.push(history.current_uri.clone());
            }
            NavDirection::GoForward => {
                history.history_back.push(history.current_uri.clone());
            }
        }

        history.current_uri = target_uri.clone();

        ui.global::<slint_bridge::NavStore>().set_current_page(target_uri.id());

        helper.on_enter(&target_uri, &ui);
        true
    }

    pub fn back(ui: Weak<AppWindow>, helper: Box<dyn NavEventHandler>, history: &mut NavHistory) -> bool {
        let history_item = history.history_back.pop();
        if let Some(uri) = history_item {
            if Self::navigate(ui, helper, history, uri.clone(), NavDirection::Back) {
                return true;
            }
            history.history_back.push(uri);
        }
        false
    }

    pub fn forward(ui: Weak<AppWindow>, helper: Box<dyn NavEventHandler>, history: &mut NavHistory) -> bool {
        let history_item = history.history_forward.pop();
        if let Some(uri) = history_item {
            if Self::navigate(ui, helper, history, uri.clone(), NavDirection::GoForward) {
                return true;
            }
            history.history_forward.push(uri);
        }
        false
    }
}
