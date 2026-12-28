//! Work that takes longer than a picture may last, done a little at a time. It is ordinary code that stops at every `pause` and
//! goes on from there when it is asked again; so it does the same things in the same order as if it were done in one go.
use std::future::{poll_fn, Future};
use std::pin::{pin, Pin};
use std::task::{Context, Poll, Waker};

/// Such work, begun and not finished yet. Nobody goes on with it but whoever holds it; thrown away, it takes along all it has made.
pub struct Slow<T>(Pin<Box<dyn Future<Output = T>>>);

impl<T> Slow<T> {
    pub fn new(work: impl Future<Output = T> + 'static) -> Slow<T> {
        Slow(Box::pin(work))
    }
    /// On to the next pause. If there is none left: what came of it. (After that it must not be asked any more.)
    pub fn go(&mut self) -> Option<T> {
        on(self.0.as_mut())
    }
    /// All the rest of it.
    pub fn finish(self) -> T {
        now(self.0)
    }
}

/// Here work may be laid down for a while: about every thousandth of a second, on a computer.
pub async fn pause() {
    let mut been = false;
    poll_fn(|_| if std::mem::replace(&mut been, true) { Poll::Ready(()) } else { Poll::Pending }).await
}

/// The same work in one go.
pub fn now<T>(work: impl Future<Output = T>) -> T {
    let mut work = pin!(work);
    loop {
        if let Some(t) = on(work.as_mut()) { return t }
    }
}

fn on<T>(work: Pin<&mut (impl Future<Output = T> + ?Sized)>) -> Option<T> {
    match work.poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(t) => Some(t),
        Poll::Pending => None,
    }
}
