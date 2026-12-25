use super::*;
use crate::easylive::CloudDevice;

#[derive(Default)]
pub(super) struct Tools {
    pub standalone: Option<String>,
    refresh: Option<mpsc::Receiver<Result<CloudAccount, String>>>,
    serial: String,
    login: Option<EasyLiveLoginModal>,
}

pub(super) fn standalone(key: &str) -> bool {
    key.strip_prefix("solo-")
        .is_some_and(|s| s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit()))
}

impl ChannelOneApp {
    pub(super) fn finish_refresh(&mut self, ctx: &egui::Context) {
        let Some(rx) = &self.management.refresh else {
            return;
        };
        let result = match rx.try_recv() {
            Err(mpsc::TryRecvError::Empty) => return,
            Err(_) => Err("Refresh interrupted.".into()),
            Ok(result) => result,
        };
        self.management.refresh = None;
        match result {
            Ok(account) => {
                let key = account_key(&account);
                if !self
                    .accounts
                    .iter()
                    .any(|a| account_key(a) == key && a.token == account.token)
                {
                    return;
                }
                let decrypt = self
                    .sources
                    .iter()
                    .find(|s| {
                        s.cloud_account
                            .as_ref()
                            .is_some_and(|a| account_key(a) == key)
                    })
                    .map(|s| s.decrypt_key.clone())
                    .unwrap_or_default();
                self.banner = format!("Synced {} EasyLive devices.", account.devices.len());
                self.banner_is_error = false;
                self.add_account(account, decrypt, ctx);
            }
            Err(err) => {
                self.banner = err;
                self.banner_is_error = true;
            }
        }
    }

    fn refresh_account(&mut self, mut account: CloudAccount, serial: String, ctx: &egui::Context) {
        let (tx, rx) = mpsc::channel();
        self.management.refresh = Some(rx);
        self.banner = "Refreshing EasyLive…".into();
        let ctx = ctx.clone();
        thread::spawn(move || {
            let result = EasyLiveClient::default()
                .list_devices(&account)
                .map(|mut devices| {
                    let sn = serial.trim();
                    if !sn.is_empty() && !devices.iter().any(|d| d.sn == sn) {
                        devices.push(CloudDevice {
                            device_id: String::new(),
                            sn: sn.into(),
                            name: format!("EasyLive {sn}"),
                            conn_type: String::new(),
                            conn_sub_type: String::new(),
                            address: String::new(),
                            port: 0,
                            channel_count: 20,
                            real_channel_num: 0,
                            online: None,
                            channels: vec![],
                        });
                    }
                    account.devices = devices;
                    account
                });
            let _ = tx.send(result);
            ctx.request_repaint();
        });
    }

    fn sign_out_standalone(&mut self, key: &str) {
        let prefix = format!("el-{key}-a-");
        if self.tour_active {
            self.stop_tour();
        }
        self.remove_a(key);
        for i in 0..self.tiles.len() {
            if self.tiles[i]
                .assignment
                .as_ref()
                .is_some_and(|a| a.source_id.starts_with(&prefix))
            {
                self.reset_tile(i);
            }
        }
        let deleted = self.settings.standalone_a.take().is_none() || vault::delete(key);
        self.management.standalone = None;
        self.save_current_settings();
        self.banner = if deleted {
            "Signed out of P2P(A)."
        } else {
            "Check Windows Credential Manager to remove the saved A sign-in."
        }
        .into();
        self.banner_is_error = !deleted;
    }

    pub(super) fn account_tools(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        ui.horizontal(|ui| {
            if let Some(key) = self.management.standalone.clone() {
                if ui.button("Sign out of P2P(A)").clicked() {
                    self.sign_out_standalone(&key);
                } else if self.settings.standalone_a.is_some()
                    && !self.a_jobs.contains_key(&key)
                    && !self
                        .sources
                        .iter()
                        .any(|s| s.source_id.starts_with(&format!("el-{key}-a-")))
                    && ui.small_button("Retry").clicked()
                {
                    self.sync_a(key, None, false, ctx);
                }
            } else if ui
                .add_sized(
                    [
                        (ui.available_width() - if self.accounts.is_empty() { 0. } else { 70. })
                            .max(100.),
                        29.,
                    ],
                    egui::Button::new("P2P(A) only…"),
                )
                .clicked()
            {
                self.management.login = Some(EasyLiveLoginModal::new());
            }
            if !self.accounts.is_empty() {
                ui.menu_button("Sync…", |ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut self.management.serial)
                            .hint_text("Optional recorder serial")
                            .char_limit(128),
                    );
                    for i in 0..self.accounts.len() {
                        if ui
                            .add_enabled(
                                self.management.refresh.is_none(),
                                egui::Button::new(format!("Refresh {}", self.accounts[i].account)),
                            )
                            .clicked()
                        {
                            let serial = std::mem::take(&mut self.management.serial);
                            self.refresh_account(self.accounts[i].clone(), serial, ctx);
                            ui.close_menu();
                        }
                    }
                });
            }
        });
        let Some(mut form) = self.management.login.take() else {
            return;
        };
        let mut open = true;
        let mut submit = false;
        egui::Window::new("Easy7 P2P(A) only")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .show(ctx, |ui| {
                ui.label("Direct only · Existing V3 streams stay connected.");
                egui::ComboBox::from_id_salt("standalone-region")
                    .selected_text(form.countries[form.selected_country_idx].label())
                    .show_ui(ui, |ui| {
                        for (i, c) in form.countries.iter().enumerate() {
                            ui.selectable_value(&mut form.selected_country_idx, i, c.label());
                        }
                    });
                ui.add(egui::TextEdit::singleline(&mut form.account).hint_text("EasyLive account"));
                ui.add(
                    egui::TextEdit::singleline(&mut form.password)
                        .password(true)
                        .hint_text("Password"),
                );
                ui.checkbox(
                    &mut form.remember,
                    "Save password in Windows Credential Manager",
                );
                submit = ui
                    .add_enabled(
                        !form.account.trim().is_empty()
                            && !form.password.is_empty()
                            && cfg!(windows),
                        egui::Button::new("Sign in"),
                    )
                    .clicked();
                if !cfg!(windows) {
                    ui.label("The P2P(A) helper runs on Windows.");
                }
            });
        if submit {
            let login = p2pa::Login {
                username: form.account.trim().into(),
                password: form.password,
                region: form.countries[form.selected_country_idx].abbr.clone(),
            };
            let key = format!(
                "solo-{}",
                id_key(&format!("{}:{}", login.region, login.username))
            );
            self.management.standalone = Some(key.clone());
            self.sync_a(key, Some(login), form.remember, ctx);
        } else if open {
            self.management.login = Some(form);
        }
    }

    pub(super) fn test_source(&mut self, id: &str, ctx: &egui::Context) {
        let Some(spec) = self.sources.iter().find(|s| s.source_id == id).cloned() else {
            return;
        };
        let tx = self.events_tx.clone();
        let ctx = ctx.clone();
        self.banner = format!("Checking {}…", spec.name);
        thread::spawn(move || {
            let result = crate::session::test_connection(&spec).unwrap_or_else(|e| e);
            let _ = tx.send(AppEvent::Probe(format!("{} · {result}", spec.name)));
            ctx.request_repaint();
        });
    }
}
