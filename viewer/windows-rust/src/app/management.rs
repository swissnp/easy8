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
    pub(super) fn open_standalone_a_login(&mut self) {
        self.management.login = Some(EasyLiveLoginModal::new());
    }

    pub(super) fn finish_refresh(&mut self, ctx: &egui::Context) {
        let Some(rx) = &self.management.refresh else {
            return;
        };
        let lang = self.lang();
        let result = match rx.try_recv() {
            Err(mpsc::TryRecvError::Empty) => return,
            Err(_) => Err(lang
                .pick("Refresh interrupted.", "การรีเฟรชถูกขัดจังหวะ")
                .into()),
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
                self.banner = match lang {
                    Language::En => format!("Synced {} EasyLive devices.", account.devices.len()),
                    Language::Th => {
                        format!("ซิงก์อุปกรณ์ EasyLive แล้ว {} เครื่อง", account.devices.len())
                    }
                };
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
        self.banner = self
            .lang()
            .pick("Refreshing EasyLive…", "กำลังรีเฟรช EasyLive…")
            .into();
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
        let lang = self.lang();
        self.banner = if deleted {
            lang.pick("Signed out of P2P(A).", "ออกจากระบบ P2P(A) แล้ว")
        } else {
            lang.pick(
                "Check Windows Credential Manager to remove the saved A sign-in.",
                "โปรดตรวจสอบ Windows Credential Manager เพื่อลบข้อมูล P2P(A) ที่บันทึกไว้",
            )
        }
        .into();
        self.banner_is_error = !deleted;
    }

    pub(super) fn account_tools(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let lang = self.lang();
        if self.management.standalone.is_some() || !self.accounts.is_empty() {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                if let Some(key) = self.management.standalone.clone() {
                    if ui
                        .small_button(lang.pick("Sign out P2P(A)", "ออก P2P(A)"))
                        .clicked()
                    {
                        self.sign_out_standalone(&key);
                    } else if self.settings.standalone_a.is_some()
                        && !self.a_jobs.contains_key(&key)
                        && !self
                            .sources
                            .iter()
                            .any(|s| s.source_id.starts_with(&format!("el-{key}-a-")))
                        && ui.small_button(lang.pick("Retry", "ลองใหม่")).clicked()
                    {
                        self.sync_a(key, None, false, ctx);
                    }
                }
                if !self.accounts.is_empty() {
                    icons::icon_menu_button(
                        ui,
                        "sync_accounts_btn",
                        icons::Icon::Refresh,
                        Some(lang.pick("Sync", "ซิงก์")),
                        false,
                        24.0,
                        lang.pick("Refresh EasyLive device list", "รีเฟรชรายการเครื่องบันทึก EasyLive"),
                        |ui| {
                            ui.add(
                                egui::TextEdit::singleline(&mut self.management.serial)
                                    .hint_text(lang.pick(
                                        "Optional recorder serial",
                                        "หมายเลขเครื่องบันทึก (ไม่บังคับ)",
                                    ))
                                    .char_limit(128),
                            );
                            for i in 0..self.accounts.len() {
                                let label = match lang {
                                    Language::En => format!("Refresh {}", self.accounts[i].account),
                                    Language::Th => format!("รีเฟรช {}", self.accounts[i].account),
                                };
                                if ui
                                    .add_enabled(
                                        self.management.refresh.is_none(),
                                        egui::Button::new(label),
                                    )
                                    .clicked()
                                {
                                    let serial = std::mem::take(&mut self.management.serial);
                                    self.refresh_account(self.accounts[i].clone(), serial, ctx);
                                    icons::close_popup(ui);
                                }
                            }
                        },
                    );
                }
            });
        }
        let Some(mut form) = self.management.login.take() else {
            return;
        };
        let mut open = true;
        let mut submit = false;
        egui::Window::new(lang.pick("Easy7 P2P(A) Sign-In", "เข้าสู่ระบบ Easy7 P2P(A)"))
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .default_width(350.0)
            .show(ctx, |ui| {
                ui.label(
                    RichText::new(lang.pick(
                        "Direct only · Existing V3 streams stay connected.",
                        "เชื่อมต่อตรงเท่านั้น · สตรีม V3 เดิมจะยังคงเชื่อมต่ออยู่",
                    ))
                    .size(11.5)
                    .color(TEXT_MUTED),
                );
                ui.add_space(6.0);
                egui::ComboBox::from_id_salt("standalone-region")
                    .selected_text(form.countries[form.selected_country_idx].label())
                    .width(320.0)
                    .show_ui(ui, |ui| {
                        for (i, c) in form.countries.iter().enumerate() {
                            ui.selectable_value(&mut form.selected_country_idx, i, c.label());
                        }
                    });
                ui.add_space(4.0);
                ui.add(
                    egui::TextEdit::singleline(&mut form.account)
                        .desired_width(320.0)
                        .hint_text(lang.pick("EasyLive account", "บัญชี EasyLive")),
                );
                ui.add(
                    egui::TextEdit::singleline(&mut form.password)
                        .password(true)
                        .desired_width(320.0)
                        .hint_text(lang.pick("Password", "รหัสผ่าน")),
                );
                ui.add_space(4.0);
                ui.checkbox(
                    &mut form.remember,
                    lang.pick(
                        "Save password in Windows Credential Manager",
                        "บันทึกรหัสผ่านใน Windows Credential Manager",
                    ),
                );
                ui.add_space(6.0);
                submit = ui
                    .add_enabled(
                        !form.account.trim().is_empty()
                            && !form.password.is_empty()
                            && cfg!(windows),
                        egui::Button::new(
                            RichText::new(lang.pick("Sign in", "เข้าสู่ระบบ"))
                                .strong()
                                .color(Color32::from_rgb(10, 32, 28)),
                        )
                        .fill(ACCENT_MINT)
                        .stroke(Stroke::NONE)
                        .corner_radius(7.0),
                    )
                    .clicked();
                if !cfg!(windows) {
                    ui.label(
                        RichText::new(lang.pick(
                            "The P2P(A) helper runs on Windows.",
                            "ตัวช่วย P2P(A) ทำงานบน Windows เท่านั้น",
                        ))
                        .size(11.5)
                        .color(TEXT_MUTED),
                    );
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
        self.banner = match self.lang() {
            Language::En => format!("Checking {}…", spec.name),
            Language::Th => format!("กำลังตรวจสอบ {}…", spec.name),
        };
        thread::spawn(move || {
            let result = crate::session::test_connection(&spec).unwrap_or_else(|e| e);
            let _ = tx.send(AppEvent::Probe(format!("{} · {result}", spec.name)));
            ctx.request_repaint();
        });
    }
}
