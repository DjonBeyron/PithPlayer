//! Состояние подключения к базе: токен задан и GitHub отвечает.
//!
//! Показывается строкой внизу панели отрезков. Проверка только читает базу
//! и идёт в фоне: при запуске, после смены токена и раз в несколько минут.

use std::sync::mpsc::{Receiver, channel};

use super::PithApp;

/// Как часто перепроверять подключение, секунды.
const RECHECK_AFTER: f64 = 300.0;

/// Что известно о подключении.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DbStatus {
    /// Проверку ещё не начинали.
    Unknown,
    Checking,
    /// База отвечает, записей в ней столько.
    Connected(usize),
    /// Токен есть, но база недоступна: причина словами.
    Failed(String),
}

pub struct DbState {
    pub status: DbStatus,
    receiver: Option<Receiver<Result<usize, String>>>,
    checked_at: f64,
}

impl Default for DbState {
    fn default() -> Self {
        Self {
            status: DbStatus::Unknown,
            receiver: None,
            checked_at: 0.0,
        }
    }
}

impl PithApp {
    /// Задан ли токен GitHub.
    pub fn db_has_token(&self) -> bool {
        self.settings.cev.is_ready()
    }

    pub fn db_status(&self) -> &DbStatus {
        &self.db.status
    }

    /// Просит перепроверить подключение (смена токена, нажатие на строку).
    pub fn recheck_db(&mut self) {
        self.db.status = DbStatus::Unknown;
    }

    /// База только что приняла запись — она, очевидно, подключена.
    pub(super) fn db_confirmed(&mut self) {
        let records = match self.db.status {
            DbStatus::Connected(n) => n,
            _ => 0,
        };

        self.db.status = DbStatus::Connected(records);
        self.db.checked_at = self.frame_time;
    }

    /// Запускает проверку, когда нужно, и забирает ответ. Каждый кадр.
    pub(super) fn poll_db(&mut self, ctx: &egui::Context) {
        if let Some(receiver) = self.db.receiver.as_ref()
            && let Ok(answer) = receiver.try_recv()
        {
            self.db.receiver = None;
            self.db.checked_at = self.frame_time;
            self.db.status = match answer {
                Ok(records) => DbStatus::Connected(records),
                Err(why) => {
                    tracing::warn!(причина = %why, "база недоступна");
                    DbStatus::Failed(why)
                }
            };
        }

        // Давно не проверяли — спросим ещё раз, но статус не сбрасываем:
        // строка не должна мигать «проверяю».
        let stale = matches!(self.db.status, DbStatus::Connected(_))
            && self.frame_time - self.db.checked_at > RECHECK_AFTER;

        if self.db.receiver.is_some() || !self.db_has_token() {
            return;
        }

        if self.db.status == DbStatus::Unknown || stale {
            self.start_db_check(ctx, !stale);
        }
    }

    fn start_db_check(&mut self, ctx: &egui::Context, show_checking: bool) {
        let Some(cev) = pith_cev::Cev::new(&self.settings.cev.token) else {
            return;
        };

        if show_checking {
            self.db.status = DbStatus::Checking;
        }

        let (sender, receiver) = channel();
        self.db.receiver = Some(receiver);
        self.db.checked_at = self.frame_time;
        let ctx = ctx.clone();

        std::thread::spawn(move || {
            let _ = sender.send(
                cev.check()
                    .map(|access| access.records)
                    .map_err(|e| e.to_string()),
            );
            ctx.request_repaint();
        });
    }
}
