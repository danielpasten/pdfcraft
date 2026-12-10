//! Help ▸ About: the framework's hosted About dialog over the app's info and the baked credits.

use craft::behavior::IconId;
use craft::ui::patterns::form_dialogs::{AboutImage, AboutInfo, AboutLink, AboutTab, HostedAbout};

use crate::PdfCraftApp;

/// The PdfCraft app icon (assets/app-icon/, MIT OR Apache-2.0); the framework draws it through its SVG picture.
const MARK: &[u8] = include_bytes!("../../../../assets/app-icon/pdfcraft-small.svg");

/// What the About tab shows: PdfCraft's name, blurb, version and icon, and the project links. A workplace build
/// (`workplace`) keeps to the name, blurb and version: IT supports the app, so there are no project links.
fn info(workplace: bool) -> AboutInfo {
    let info = AboutInfo::new(
        "PdfCraft",
        tl!("A clean-room, open-source PDF application written in Rust. MIT OR Apache-2.0."),
        pdfcraft_engine::build_info::version(),
    )
    .mark(AboutImage::svg("PdfCraft", MARK));
    if workplace {
        return info;
    }
    info.built_with("Rendering: hayro (bootstrap) · UI: egui · Icons: Lucide (ISC) · Fonts: Inter, JetBrains Mono, Dancing Script (OFL)")
        .links(pdfcraft_engine::links::LINKS.iter().map(|l| AboutLink::new(tl!(l.label).to_string(), l.url).icon(IconId::new(l.icon))))
}

impl PdfCraftApp {
    /// Opens the About window on `tab` (Help ▸ About, `help.about`).
    pub(crate) fn open_about(&mut self, tab: AboutTab) {
        crate::dialogs::host::open(self, HostedAbout::new(info(self.workplace), crate::credits_data::credits()).tab(tab));
    }

    /// Opens the link the user activated in the About window, the way the `help.*` link commands do.
    pub(crate) fn about_pass(&mut self, _ctx: &egui::Context) {
        let Some(url) = self.dialogs.get_mut::<HostedAbout>().and_then(HostedAbout::take_link) else {
            return;
        };
        self.open_url(&url);
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn about_community_links_keep_their_icons_and_destinations() {
        let info = super::info(false);
        assert_eq!(info.links.len(), pdfcraft_engine::links::LINKS.len());
        assert!(super::info(true).links.is_empty(), "a workplace build has no project links");
        for (shown, expected) in info.links.iter().zip(pdfcraft_engine::links::LINKS) {
            assert_eq!(shown.url, expected.url);
            assert_eq!(shown.icon, Some(craft::behavior::IconId::new(expected.icon)));
        }
    }
}
