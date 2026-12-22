use std::fmt;
use std::future::Future;
use std::pin::Pin;

use crate::HyzmatError;

/// One page of a list, with the cursor of the next one.
#[derive(Debug)]
pub struct Page<T> {
    /// The items of this page.
    pub items: Vec<T>,
    /// The cursor of the next page, `None` on the last page.
    pub next: Option<String>,
}

type PageFuture<T> = Pin<Box<dyn Future<Output = Result<Page<T>, HyzmatError>> + Send>>;

/// Walks all pages of a list, one item at a time.
///
/// ```ignore
/// let mut messages = client.messages().iterate(Default::default());
/// while let Some(message) = messages.next().await {
///     println!("{}", message?.id);
/// }
/// ```
///
/// After an error it ends.
pub struct Pager<T> {
    fetch: Box<dyn FnMut(Option<String>) -> PageFuture<T> + Send>,
    items: std::vec::IntoIter<T>,
    cursor: Option<String>,
    done: bool,
}

impl<T> Pager<T> {
    /// Creates a pager. `fetch` gets the cursor of the page to load, first `start`.
    pub fn new<F, Fut>(start: Option<String>, mut fetch: F) -> Self
    where
        T: 'static,
        F: FnMut(Option<String>) -> Fut + Send + 'static,
        Fut: Future<Output = Result<Page<T>, HyzmatError>> + Send + 'static,
    {
        Self {
            fetch: Box::new(move |cursor| -> PageFuture<T> { Box::pin(fetch(cursor)) }),
            items: Vec::new().into_iter(),
            cursor: start,
            done: false,
        }
    }

    /// The next item, `None` after the last one.
    pub async fn next(&mut self) -> Option<Result<T, HyzmatError>> {
        loop {
            if let Some(item) = self.items.next() {
                return Some(Ok(item));
            }
            if self.done {
                return None;
            }
            match (self.fetch)(self.cursor.clone()).await {
                Ok(page) => {
                    // A cursor that does not move would loop forever.
                    self.done = page.next.is_none() || page.next == self.cursor;
                    self.cursor = page.next;
                    self.items = page.items.into_iter();
                }
                Err(error) => {
                    self.done = true;
                    return Some(Err(error));
                }
            }
        }
    }
}

impl<T> fmt::Debug for Pager<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Pager")
            .field("cursor", &self.cursor)
            .field("done", &self.done)
            .finish_non_exhaustive()
    }
}
