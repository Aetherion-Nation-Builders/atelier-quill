//! Community and project links: the Nation button (app bar) and the URLs About and Home list.
//! Icons are Lucide's (ISC). Atelier: the button and links point at the Nation and our own pages
//! (`docs/brand.md`); the command ids keep their upstream names.

use craft::behavior::IconId;
use craft::ui::buttons::Button;
use craft::ui::contract::{Props, Show};
use craft::ui::primitives::IconSpec;
use egui::Ui;

use crate::VectorcraftApp;

/// The Nation button: the app's filled push button with no edge, as production's app bar drew it.
/// It opens the community link.
pub fn discord_button(app: &mut VectorcraftApp, ui: &mut Ui) {
    let icon = IconSpec::svg(IconId::new("message-circle"));
    let shown = Button::new(tl!("Nation")).icon(icon).tooltip(tl!("Join the Nation (aetherionnnation.com)")).show(ui);
    if shown.clicks > 0 {
        app.open_link("help.discord");
    }
}

/// The website, app page and GitHub links as (English label, URL), in that order: the one source
/// About and Home list them from.
pub fn link_urls(app: &mut VectorcraftApp) -> [(&'static str, String); 3] {
    let l = app.session.execute("help.links", &serde_json::json!({})).unwrap_or_default();
    let url = |k: &str| l[k].as_str().unwrap_or("").to_string();
    [(tl!("Atelier suite"), url("website")), (tl!("Atelier Quill website"), url("appPage")), (tl!("Source code on GitHub"), url("github"))]
}
