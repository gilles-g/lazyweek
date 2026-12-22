use std::ops::Range;

#[derive(Debug, Default)]
pub struct DetailCursor {
    card: usize,
    offset: usize,
    height: usize,
    is_paging: bool,
}

impl DetailCursor {
    pub fn card(&self) -> usize {
        self.card
    }

    pub fn offset(&self) -> usize {
        self.offset
    }

    pub fn select(&mut self, card: usize) {
        self.card = card;
        self.is_paging = false;
    }

    pub fn select_previous(&mut self) {
        self.select(self.card.saturating_sub(1));
    }

    pub fn select_next(&mut self, card_count: usize) {
        self.select((self.card + 1).min(card_count.saturating_sub(1)));
    }

    pub fn page_up(&mut self) {
        self.offset = self.offset.saturating_sub(self.page());
        self.is_paging = true;
    }

    pub fn page_down(&mut self) {
        self.offset += self.page();
        self.is_paging = true;
    }

    pub fn fit(&mut self, cards: &[Range<usize>], line_count: usize, height: usize) {
        self.height = height;
        self.card = self.card.min(cards.len().saturating_sub(1));

        if self.is_paging {
            self.offset = self.offset.min(line_count.saturating_sub(height));
            self.select_a_visible_card(cards);
        } else {
            self.reveal_the_card(cards);
            self.offset = self.offset.min(line_count.saturating_sub(height));
        }
    }

    fn page(&self) -> usize {
        self.height.saturating_sub(1).max(1)
    }

    fn reveal_the_card(&mut self, cards: &[Range<usize>]) {
        let Some(lines) = cards.get(self.card) else {
            return;
        };

        if lines.end > self.offset + self.height {
            self.offset = lines.end - self.height;
        }

        self.offset = self.offset.min(lines.start);
    }

    fn select_a_visible_card(&mut self, cards: &[Range<usize>]) {
        let visible = self.offset..self.offset + self.height;
        let is_visible = |lines: &Range<usize>| visible.contains(&lines.start);

        if cards.get(self.card).is_some_and(is_visible) {
            return;
        }

        if let Some(first) = cards.iter().position(is_visible) {
            self.card = first;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::DetailCursor;

    const CARDS: [std::ops::Range<usize>; 3] = [0..4, 4..8, 8..20];

    #[test]
    fn it_should_scroll_just_enough_to_reveal_the_selected_card() {
        let mut cursor = DetailCursor::default();
        cursor.select(1);
        cursor.fit(&CARDS, 20, 6);

        assert_eq!(2, cursor.offset());
    }

    #[test]
    fn it_should_show_the_top_of_a_card_taller_than_the_screen() {
        let mut cursor = DetailCursor::default();
        cursor.select(2);
        cursor.fit(&CARDS, 20, 6);

        assert_eq!(8, cursor.offset());
    }

    #[test]
    fn it_should_page_to_the_end_and_no_further() {
        let mut cursor = DetailCursor::default();
        cursor.fit(&CARDS, 20, 6);

        for _ in 0..10 {
            cursor.page_down();
            cursor.fit(&CARDS, 20, 6);
        }

        assert_eq!(14, cursor.offset());
    }

    #[test]
    fn it_should_select_a_card_that_paging_left_on_screen() {
        let mut cursor = DetailCursor::default();
        cursor.fit(&CARDS, 20, 6);
        cursor.page_down();
        cursor.fit(&CARDS, 20, 6);

        assert_eq!((5, 2), (cursor.offset(), cursor.card()));
    }

    #[test]
    fn it_should_stay_on_the_last_card() {
        let mut cursor = DetailCursor::default();

        for _ in 0..10 {
            cursor.select_next(CARDS.len());
        }

        assert_eq!(2, cursor.card());
    }

    #[test]
    fn it_should_accept_a_week_without_any_card() {
        let mut cursor = DetailCursor::default();
        cursor.select_next(0);
        cursor.fit(&[], 7, 20);

        assert_eq!((0, 0), (cursor.offset(), cursor.card()));
    }
}
