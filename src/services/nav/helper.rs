use super::{traits::NavEventHandler, types::*};
use crate::slint_bridge;
use slint::ComponentHandle;

pub fn navigate(
    helper: Box<dyn NavEventHandler>,
    history: &mut NavHistory,
    target_uri: NavURI,
    direction: NavDirection,
) -> bool {
    println!(
        "Current URI: {:?}, Target URI: {:?}",
        history.current_uri, target_uri
    );
    let Some(ui) = helper.ui().upgrade() else {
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

    ui.global::<slint_bridge::NavStore>()
        .set_current_page(target_uri.id());

    helper.on_enter(&target_uri, &ui);
    true
}

pub fn back(helper: Box<dyn NavEventHandler>, history: &mut NavHistory) -> bool {
    let history_item = history.history_back.pop();
    if let Some(uri) = history_item {
        if navigate(helper, history, uri.clone(), NavDirection::Back) {
            return true;
        }
        history.history_back.push(uri);
    }
    false
}

pub fn forward(helper: Box<dyn NavEventHandler>, history: &mut NavHistory) -> bool {
    let history_item = history.history_forward.pop();
    if let Some(uri) = history_item {
        if navigate(helper, history, uri.clone(), NavDirection::GoForward) {
            return true;
        }
        history.history_forward.push(uri);
    }
    false
}
