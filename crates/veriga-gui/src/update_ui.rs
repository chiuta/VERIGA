//! „Caută versiune nouă”: o fereastră mică. Cererea pornește numai la clic pe butonul din ea,
//! lângă care scrie cine este contactat.

use std::sync::mpsc::{Receiver, TryRecvError};

use eframe::egui;
use veriga_core::update::{self, Outcome};

use crate::bounded::Bounded;

#[derive(Default)]
pub struct UpdateUi {
    pub open: bool,
    pending: Option<Receiver<Result<Outcome, update::Error>>>,
    last: Option<Result<Outcome, update::Error>>,
}

impl UpdateUi {
    fn start(&mut self, ctx: &egui::Context, proxy: Option<String>) {
        let (tx, rx) = std::sync::mpsc::channel();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let r = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .map_err(|e| update::Error::Network(e.to_string()))
                .and_then(|rt| rt.block_on(update::check(proxy.as_deref())));
            let _ = tx.send(r);
            ctx.request_repaint();
        });
        self.pending = Some(rx);
        self.last = None;
    }

    fn poll(&mut self) {
        let Some(rx) = &self.pending else { return };
        match rx.try_recv() {
            Ok(r) => self.last = Some(r),
            Err(TryRecvError::Disconnected) => self.last = Some(Err(update::Error::BadResponse)),
            Err(TryRecvError::Empty) => return,
        }
        self.pending = None;
    }

    pub fn show(&mut self, ctx: &egui::Context, english: bool, proxy: Option<&str>) {
        self.poll();
        if !self.open {
            return;
        }
        let t = |ro: &'static str, en: &'static str| if english { en } else { ro };
        let proxy = proxy.filter(|p| !p.trim().is_empty());
        let mut open = true;
        egui::Window::new(t("Versiune nouă", "New version"))
            .bounded(ctx)
            .resizable(false)
            // dialog scurt: înălțimea urmează textul, deci fără zonă de derulare
            .scroll([false, false])
            .default_width(420.0)
            .open(&mut open)
            .show(ctx, |ui| {
                ui.label(format!("VERIGA {}", update::CURRENT));
                ui.label(update::notice(proxy.is_some()));
                ui.horizontal(|ui| {
                    let button =
                        egui::Button::new(t("Caută versiune nouă", "Check for a new version"));
                    if ui.add_enabled(self.pending.is_none(), button).clicked() {
                        self.start(ctx, proxy.map(String::from));
                    }
                    if self.pending.is_some() {
                        ui.spinner();
                    }
                });
                match &self.last {
                    Some(Ok(o)) => {
                        ui.label(o.message(update::CURRENT));
                        if matches!(o, Outcome::Newer { .. })
                            && ui
                                .button(t("Deschide pagina versiunilor", "Open the releases page"))
                                .clicked()
                        {
                            crate::open_in_browser(update::RELEASES_URL);
                        }
                    }
                    Some(Err(e)) => {
                        ui.colored_label(ui.visuals().error_fg_color, e.to_string());
                    }
                    None => {}
                }
            });
        self.open = open;
    }
}
