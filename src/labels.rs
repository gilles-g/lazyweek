use crate::domain::{Chantier, Commit, Depot, GrilleDActivite, SemaineDActivite};
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

pub const CELL_WIDTH: usize = 4;

pub const DAY_LABEL_WIDTH: usize = 10;

pub const NO_ACTIVITY: &str = "No activity in this period.";

pub const NO_COMMITS: &str = "no commits";

const ELLIPSIS: char = '…';

pub fn counted(count: usize, noun: &str) -> String {
    let plural = if count == 1 { "" } else { "s" };

    format!("{count} {noun}{plural}")
}

pub fn blank_when_zero(count: usize) -> String {
    if count == 0 {
        return String::new();
    }

    count.to_string()
}

pub fn cells(contents: impl Iterator<Item = String>) -> String {
    contents
        .map(|content| format!("{content:>CELL_WIDTH$}"))
        .collect::<Vec<_>>()
        .concat()
}

pub fn width_of_row_names(grid: &GrilleDActivite, total: &str) -> usize {
    grid.depots()
        .iter()
        .map(|depot| printable(depot.name()).width())
        .fold(total.width(), usize::max)
}

pub fn title_of(week: &SemaineDActivite) -> String {
    titled(week, &counted(week.touched_depot_count(), "repo"))
}

pub fn title_of_depot(week: &SemaineDActivite, depot: &Depot, width: usize) -> String {
    let room = width.saturating_sub(titled(week, "").width());

    titled(week, &cut_left(&printable(depot.name()), room))
}

fn titled(week: &SemaineDActivite, scope: &str) -> String {
    format!(
        "{} · {} · {} · {scope}",
        week.week().short_label(),
        week.week().label(),
        counted(week.commit_count(), "commit"),
    )
}

pub fn title_of_chantier(chantier: &Chantier) -> String {
    let label = printable(chantier.label());

    if chantier.is_linked_to_ticket() {
        return format!("{} {label}", chantier.reference());
    }

    label
}

pub fn line_of_commit(commit: &Commit) -> String {
    format!(
        "{}  {}  {}",
        commit.short_hash(),
        commit.created_at().format("%H:%M"),
        printable(commit.subject()),
    )
}

/// Un sujet de commit peut porter des séquences d'échappement que le terminal exécuterait.
pub fn printable(text: &str) -> String {
    text.chars()
        .filter(|character| !character.is_control())
        .collect()
}

pub fn width_of(text: &str) -> usize {
    text.width()
}

pub fn cut_right(text: &str, width: usize) -> String {
    if text.width() <= width {
        return text.to_owned();
    }

    let mut kept = fitting(text.chars(), width.saturating_sub(1));
    kept.push(ELLIPSIS);

    kept.into_iter().collect()
}

pub fn cut_left(text: &str, width: usize) -> String {
    if text.width() <= width {
        return text.to_owned();
    }

    let mut kept = fitting(text.chars().rev(), width.saturating_sub(1));
    kept.push(ELLIPSIS);

    kept.into_iter().rev().collect()
}

pub fn padded(text: &str, width: usize) -> String {
    format!("{text}{}", " ".repeat(width.saturating_sub(text.width())))
}

fn fitting(characters: impl Iterator<Item = char>, width: usize) -> Vec<char> {
    let mut used = 0;

    characters
        .take_while(|character| {
            used += character.width().unwrap_or_default();

            used <= width
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{counted, cut_left, cut_right, padded, printable};

    #[test]
    fn it_should_only_use_the_singular_for_one() {
        assert_eq!("0 commits", counted(0, "commit"));
        assert_eq!("1 commit", counted(1, "commit"));
        assert_eq!("2 commits", counted(2, "commit"));
    }

    #[test]
    fn it_should_keep_the_end_of_a_depot_name() {
        assert_eq!(
            "…illes-g/dev-gourou",
            cut_left("github/gilles-g/dev-gourou", 19)
        );
        assert_eq!("boutique", cut_left("boutique", 8));
    }

    #[test]
    fn it_should_keep_the_start_of_a_subject() {
        assert_eq!("feat: rech…", cut_right("feat: recherche", 11));
    }

    #[test]
    fn it_should_measure_wide_characters() {
        assert_eq!("日…", cut_right("日本語", 4));
        assert_eq!("日本  ", padded("日本", 6));
    }

    #[test]
    fn it_should_neutralize_an_escape_sequence() {
        assert_eq!("fix: [31mrouge", printable("fix: \x1b[31mrouge\x07"));
    }
}
