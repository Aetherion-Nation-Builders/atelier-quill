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

#[cfg(test)]
mod tests {
    use super::*;

    /// The URLs the frame after `app`'s last action asked to open.
    fn opened_in_frame(app: &mut VectorcraftApp, ctx: &egui::Context) -> Vec<String> {
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| app.tick(ui.ctx()));
        out.textures_delta.clear();
        out.platform_output
            .commands
            .into_iter()
            .filter_map(|c| match c {
                egui::OutputCommand::OpenUrl(open) => Some(open.url),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn link_clicks_open_the_right_urls() {
        let mut app = VectorcraftApp::new(vectorcraft_engine::Session::new(), Default::default());
        let ctx = crate::testing::ui_context();
        let mut opened = vec![];
        for id in ["help.discord", "help.website", "help.appPage", "help.github"] {
            crate::menus::invoke(&mut app, id, serde_json::json!({}));
            opened.extend(opened_in_frame(&mut app, &ctx));
        }
        assert_eq!(
            opened,
            [
                "https://www.aetherionnnation.com",
                "https://www.aetherionnnation.com/atelier",
                "https://www.aetherionnnation.com/atelier/quill",
                "https://github.com/Aetherion-Nation-Builders/atelier-quill"
            ]
        );
        // The control channel / MCP path returns the URL without opening a browser.
        let v = app.run("help.discord", serde_json::json!({})).unwrap();
        assert_eq!(v["url"], "https://www.aetherionnnation.com");
        assert!(opened_in_frame(&mut app, &ctx).is_empty(), "nothing more is opened");
    }

    #[test]
    fn link_urls_reads_the_three_help_links() {
        crate::i18n::set_current(crate::i18n::Lang::EN);
        let mut app = VectorcraftApp::new(vectorcraft_engine::Session::new(), Default::default());
        let links = link_urls(&mut app);
        assert_eq!(links.each_ref().map(|(label, _)| *label), ["Atelier suite", "Atelier Quill website", "Source code on GitHub"]);
        for (label, url) in &links {
            assert!(url.starts_with("https://"), "{label}: {url}");
        }
        assert_eq!(links, link_urls(&mut app), "the order is stable");
    }
}
