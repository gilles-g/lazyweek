use std::cmp::Ordering;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NonEmpty<T> {
    first: T,
    rest: Vec<T>,
}

impl<T> NonEmpty<T> {
    pub fn new(first: T, rest: Vec<T>) -> Self {
        Self { first, rest }
    }

    pub fn from_vec(items: Vec<T>) -> Option<Self> {
        let mut items = items.into_iter();
        let first = items.next()?;

        Some(Self {
            first,
            rest: items.collect(),
        })
    }

    pub fn first(&self) -> &T {
        &self.first
    }

    pub fn last(&self) -> &T {
        self.rest.last().unwrap_or(&self.first)
    }

    pub fn iter(&self) -> std::iter::Chain<std::iter::Once<&T>, std::slice::Iter<'_, T>> {
        std::iter::once(&self.first).chain(self.rest.iter())
    }

    pub fn len(&self) -> usize {
        1 + self.rest.len()
    }

    pub fn is_empty(&self) -> bool {
        false
    }

    #[must_use]
    pub fn sorted_by<F>(self, mut compare: F) -> Self
    where
        F: FnMut(&T, &T) -> Ordering,
    {
        let mut all: Vec<T> = std::iter::once(self.first).chain(self.rest).collect();
        all.sort_by(&mut compare);

        Self::from_vec(all).expect("le tri conserve les éléments de la liste")
    }
}

impl<'a, T> IntoIterator for &'a NonEmpty<T> {
    type Item = &'a T;
    type IntoIter = std::iter::Chain<std::iter::Once<&'a T>, std::slice::Iter<'a, T>>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

#[cfg(test)]
mod tests {
    use super::NonEmpty;

    #[test]
    fn it_should_refuse_an_empty_vec() {
        assert!(NonEmpty::<u8>::from_vec(vec![]).is_none());
    }

    #[test]
    fn it_should_expose_its_first_element_without_option() {
        let list = NonEmpty::from_vec(vec![3, 1, 2]).expect("liste non vide");

        assert_eq!(&3, list.first());
        assert_eq!(3, list.len());
        assert_eq!(vec![&3, &1, &2], list.iter().collect::<Vec<_>>());
    }

    #[test]
    fn it_should_keep_insertion_order_on_ties() {
        let list = NonEmpty::from_vec(vec![("b", 1), ("a", 1), ("c", 2)])
            .expect("liste non vide")
            .sorted_by(|left, right| right.1.cmp(&left.1));

        assert_eq!(
            vec![&("c", 2), &("b", 1), &("a", 1)],
            list.iter().collect::<Vec<_>>(),
        );
    }
}
