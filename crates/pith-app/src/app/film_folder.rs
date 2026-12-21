//! Папка картины внутри папки вывода: отрезки ложатся в подпапку с чистым
//! названием фильма или сериала — тем же, что уходит в базу.

use std::path::{Path, PathBuf};

use super::PithApp;

impl PithApp {
    /// Название картины для папки: то, под которым видео уходило в базу;
    /// пока не выгружали — название из состава, иначе из имени файла.
    pub(super) fn film_folder_title(&self) -> Option<String> {
        let video = self.current_video_name()?;

        let title = self
            .film_titles
            .get(&video)
            .map(str::to_string)
            .or_else(|| {
                self.actors_state()
                    .cast
                    .as_ref()
                    .map(|cast| cast.title.clone())
                    .filter(|title| !title.trim().is_empty())
            })
            .or_else(|| pith_tmdb::parse_file_name(&video).map(|query| query.title))
            .unwrap_or(video);

        Some(title)
    }

    /// Папка отрезков этой картины внутри `base`. Создаётся при нарезке.
    pub(super) fn film_dir(&self, base: PathBuf) -> PathBuf {
        match self.film_folder_title() {
            Some(title) => in_film_folder(&base, &title),
            None => base,
        }
    }
}

/// `base/<название>`; если `base` уже называется так — он сам.
pub(super) fn in_film_folder(base: &Path, title: &str) -> PathBuf {
    // Вопрос в имени папки Windows не принимает, а в названиях фильмов он
    // встречается: просто убираем.
    let name = pith_fragments::sanitize(&title.replace('?', ""));

    if name.is_empty() {
        return base.to_path_buf();
    }

    let already = base
        .file_name()
        .is_some_and(|last| last.to_string_lossy().eq_ignore_ascii_case(&name));

    if already {
        base.to_path_buf()
    } else {
        base.join(name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn папка_картины_внутри_папки_вывода() {
        let dir = in_film_folder(Path::new("D:\\Clips"), "Во все тяжкие");

        assert!(dir.ends_with("Во все тяжкие"));
        assert!(dir.starts_with("D:\\Clips"));
    }

    #[test]
    fn папка_уже_с_таким_названием_не_дублируется() {
        let dir = in_film_folder(Path::new("D:\\Clips\\Titanic"), "titanic");

        assert_eq!(dir, Path::new("D:\\Clips\\Titanic"));
    }

    #[test]
    fn недопустимые_знаки_убираются() {
        let dir = in_film_folder(Path::new("base"), "Что? Где: когда");

        assert!(dir.ends_with("Что Где когда"));
    }

    #[test]
    fn пустое_название_оставляет_папку_как_есть() {
        assert_eq!(in_film_folder(Path::new("base"), "  "), Path::new("base"));
    }
}
