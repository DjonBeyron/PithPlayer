//! Несколько актёров у одной закладки.
//!
//! Хранятся одной строкой через « || » — ровно так они и уходят в базу:
//! `актёр1 || актёр2`. Строка из одного актёра выглядит как раньше, поэтому
//! старые закладки читаются без переноса данных.

/// Разделитель актёров в строке.
pub const ACTOR_SEPARATOR: &str = " || ";

/// Актёры строки по одному: пустые и лишние пробелы отброшены.
pub fn split_actors(text: &str) -> Vec<String> {
    text.split("||")
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .map(str::to_string)
        .collect()
}

/// Собирает строку из актёров; повторы убираются, порядок сохраняется.
pub fn join_actors<S: AsRef<str>>(parts: &[S]) -> String {
    let mut seen: Vec<&str> = Vec::new();

    for part in parts.iter().map(|p| p.as_ref().trim()) {
        if !part.is_empty() && !seen.contains(&part) {
            seen.push(part);
        }
    }

    seen.join(ACTOR_SEPARATOR)
}

/// Добавляет актёра к уже записанным. Такой же второй раз не добавляется.
pub fn append_actor(existing: &str, new: &str) -> String {
    let mut parts = split_actors(existing);
    parts.push(new.to_string());

    join_actors(&parts)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn строка_делится_и_собирается_через_два_штриха() {
        let parts = split_actors(" Леон (герой)||Клэр ");

        assert_eq!(parts, vec!["Леон (герой)", "Клэр"]);
        assert_eq!(join_actors(&parts), "Леон (герой) || Клэр");
    }

    #[test]
    fn один_актёр_выглядит_как_раньше() {
        assert_eq!(join_actors(&["Леон"]), "Леон");
        assert_eq!(split_actors("Леон"), vec!["Леон"]);
    }

    #[test]
    fn пустое_и_повторы_отбрасываются() {
        assert_eq!(join_actors(&["Леон", " ", "Леон", "Клэр"]), "Леон || Клэр");
        assert!(split_actors(" || ").is_empty());
    }

    #[test]
    fn добавление_к_записанным() {
        assert_eq!(append_actor("Леон", "Клэр"), "Леон || Клэр");
        assert_eq!(append_actor("Леон", "Леон"), "Леон");
        assert_eq!(append_actor("", "Клэр"), "Клэр");
    }
}
