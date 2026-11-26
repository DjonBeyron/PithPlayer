//! Настройки нарезки и просмотра отрезков.

use serde::{Deserialize, Serialize};

/// Настройки нарезки отрезков (PLAN.md §6.4).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FragmentSettings {
    /// Куда складывать вырезанные фрагменты.
    pub output_dir: Option<std::path::PathBuf>,
    /// Длительность фрагмента, секунды.
    pub duration_sec: u32,
    /// Отступ назад от метки, секунды.
    pub buffer_sec: u32,
    /// На сколько секунд раньше метки встаёт плеер, когда в списке нажали
    /// закладку. Только для просмотра: сама метка и нарезка не двигаются.
    pub preview_offset_sec: u32,
    /// Перекодировать вместо перепаковки.
    ///
    /// По умолчанию выключено: перепаковка в десятки раз быстрее и не
    /// теряет качества. Включается, когда нужен старт строго по метке
    /// или целевая программа не принимает исходный кодек.
    pub reencode: bool,
    /// Приводить звук к AAC, оставляя видео копией.
    ///
    /// Включено по умолчанию, как в v4: Premiere Pro и After Effects не
    /// читают EAC3, DTS и подобные дорожки — файл открывается, но звука
    /// в нём для монтажной программы нет. Видео при этом не перекодируется.
    pub audio_aac: bool,
    /// Сколько фрагментов резать одновременно. Ноль — определить самим.
    pub parallel_jobs: usize,
}

impl Default for FragmentSettings {
    fn default() -> Self {
        Self {
            output_dir: None,
            duration_sec: 18,
            buffer_sec: 5,
            preview_offset_sec: 3,
            reencode: false,
            audio_aac: true,
            parallel_jobs: 0,
        }
    }
}
