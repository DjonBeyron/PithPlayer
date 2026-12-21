//! Хранилище данных пользователя: настройки, позиции просмотра, закладки.
//!
//! Запись атомарная, форматы версионируются, повреждённый файл не роняет
//! плеер (CLAUDE.md, раздел «Данные пользователя»).

mod bookmarks;
mod cast;
mod cast_manual;
mod cev;
mod deepl;
mod dev;
mod error;
mod file;
mod file_key;
mod film_titles;
mod fragments;
mod history;
mod hotkeys;
mod language;
mod migration;
mod migration_v4_settings;
mod ocr;
mod paths;
mod settings;
mod subtitle_layout;
mod subtitle_priority;
mod transcriptions;
mod watch_positions;

pub use bookmarks::{
    ACTOR_SEPARATOR, BookmarkList, Bookmarks, DEFAULT_LIST, ListError, TimeBookmark,
    VideoBookmarks, append_actor, join_actors, split_actors,
};
pub use cast::{CastMember, CastStore, LOCAL_PHOTO, VideoCast};
pub use cev::CevSettings;
pub use deepl::{DeeplSettings, LANGUAGES as DEEPL_LANGUAGES};
pub use dev::DevSettings;
pub use error::{Result, StoreError};
pub use file_key::{FileKey, file_key, key_from_parts};
pub use film_titles::FilmTitles;
pub use fragments::FragmentSettings;
pub use history::{CAPACITY as HISTORY_CAPACITY, History};
pub use hotkeys::{Binding, Command, Hotkeys};
pub use language::Language;
pub use migration::{MigrationReport, migrate_watch_positions};
pub use migration_v4_settings::{migrate_bookmarks, migrate_settings, migrate_subtitle_priority};
pub use ocr::{OcrSettings, Zone};
pub use paths::DataPaths;
pub use settings::{DEFAULT_PANEL_WIDTH, MIN_PANEL_WIDTH, Settings, WindowGeometry};
pub use subtitle_layout::SubtitleLayout;
pub use subtitle_priority::{SubtitlePriority, score as tag_score};
pub use transcriptions::{Sound, SoundStore};
pub use watch_positions::{WatchPosition, WatchPositions, is_worth_remembering};
