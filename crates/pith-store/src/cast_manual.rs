//! Состав, вписанный руками: название, люди, фотографии.
//!
//! Продолжение `cast.rs`: те же данные и тот же файл, но правит их человек,
//! а не база фильмов. Вписанные люди имеют отрицательный номер.

use crate::cast::{CastMember, CastStore, VideoCast};

impl CastStore {
    /// Открывать ли окно актёров в ручном режиме.
    pub fn manual_mode(&self) -> bool {
        self.data.manual_mode
    }

    pub fn set_manual_mode(&mut self, on: bool) {
        if self.data.manual_mode != on {
            self.data.manual_mode = on;
            self.save();
        }
    }

    /// Состав картины для правки руками; создаётся пустым, если его не было.
    fn manual_cast(&mut self, video: &str) -> &mut VideoCast {
        if self.for_video(video).is_none() {
            self.data.videos.push(VideoCast {
                video_file_name: video.to_string(),
                title: String::new(),
                year: None,
                members: Vec::new(),
                manual: true,
            });
        }

        self.data
            .videos
            .iter_mut()
            .find(|v| v.video_file_name == video)
            .expect("состав только что создан")
    }

    /// Вписывает название картины руками.
    pub fn set_title(&mut self, video: &str, title: &str) {
        let title = title.trim();
        let cast = self.manual_cast(video);

        if cast.title != title {
            cast.title = title.to_string();
            self.save();
        }
    }

    /// Добавляет человека руками. Номер — отрицательный, чтобы не пересечься
    /// с номерами базы фильмов. Возвращает номер.
    pub fn add_manual_member(
        &mut self,
        video: &str,
        name: &str,
        role: Option<String>,
        photo: Option<String>,
    ) -> i64 {
        let cast = self.manual_cast(video);
        let id = cast.members.iter().map(|m| m.id).min().unwrap_or(0).min(0) - 1;

        cast.members.push(CastMember {
            id,
            name: name.trim().to_string(),
            role: role.filter(|r| !r.trim().is_empty()),
            photo,
        });
        self.save();

        id
    }

    /// Меняет фотографию человека.
    pub fn set_member_photo(&mut self, video: &str, id: i64, photo: Option<String>) -> bool {
        let Some(member) = self
            .data
            .videos
            .iter_mut()
            .find(|v| v.video_file_name == video)
            .and_then(|v| v.members.iter_mut().find(|m| m.id == id))
        else {
            return false;
        };

        member.photo = photo;
        self.save();
        true
    }

    /// Убирает человека из состава.
    pub fn remove_member(&mut self, video: &str, id: i64) -> bool {
        let Some(cast) = self
            .data
            .videos
            .iter_mut()
            .find(|v| v.video_file_name == video)
        else {
            return false;
        };

        let before = cast.members.len();
        cast.members.retain(|m| m.id != id);

        let removed = cast.members.len() != before;
        if removed {
            self.save();
        }
        removed
    }
}
