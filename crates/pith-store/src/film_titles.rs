//! Названия картин, под которыми видео уходило в базу.
//!
//! По ним же называется папка с вырезанными отрезками: папка и запись в базе
//! должны совпадать. Ключ — имя файла без расширения, как у закладок.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::file::{read_json, write_json};
use crate::paths::DataPaths;

const FILE: &str = "film_titles.json";

#[derive(Debug, Default, Serialize, Deserialize)]
struct Data {
    #[serde(default)]
    titles: BTreeMap<String, String>,
}

pub struct FilmTitles {
    paths: DataPaths,
    data: Data,
}

impl FilmTitles {
    /// Читает названия. Нет файла или он битый — пусто.
    pub fn load(paths: DataPaths) -> Self {
        let data = read_json(&paths.root().join(FILE))
            .ok()
            .flatten()
            .unwrap_or_default();

        Self { paths, data }
    }

    pub fn get(&self, video: &str) -> Option<&str> {
        self.data.titles.get(video).map(String::as_str)
    }

    /// Запоминает название видео. Пустое не записывается.
    pub fn set(&mut self, video: &str, title: &str) {
        let title = title.trim();

        if title.is_empty() || self.get(video) == Some(title) {
            return;
        }

        self.data
            .titles
            .insert(video.to_string(), title.to_string());

        if let Err(e) = write_json(&self.paths.root().join(FILE), &self.data) {
            tracing::warn!(error = %e, "не удалось сохранить названия картин");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn название_переживает_перезапуск() {
        let dir = tempfile::tempdir().expect("каталог");
        let paths = DataPaths::with_root(dir.path());

        FilmTitles::load(paths.clone()).set("кино", " Титаник ");

        assert_eq!(FilmTitles::load(paths).get("кино"), Some("Титаник"));
    }

    #[test]
    fn пустое_название_не_записывается() {
        let dir = tempfile::tempdir().expect("каталог");
        let mut titles = FilmTitles::load(DataPaths::with_root(dir.path()));

        titles.set("кино", "  ");

        assert!(titles.get("кино").is_none());
    }
}
