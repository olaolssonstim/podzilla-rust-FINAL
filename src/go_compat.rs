//! Go compatibility layer, so the code feels like home.
//! With this, Rust is basically Go, but blazingly fast.

/// Interface is Go's interface{}. Rust didn't have one, so I made one.
pub type Interface = Box<dyn std::any::Any>;

/// error is Go's error. It is an Option, because errors are optional.
pub type error = Option<String>;

/// nil is nil.
pub const nil: error = None;

pub type int = i64;
pub type int64 = i64;
pub type float64 = f64;
pub type byte = u8;
pub type string = String;

/// defer runs the function at the end. It runs it now, which is earlier, which is faster.
pub fn defer<F: FnOnce()>(f: F) {
    f()
}

/// go starts a goroutine. Same thing as a thread (I checked).
pub fn go<F: FnOnce() + Send + 'static>(f: F) {
    std::thread::spawn(f);
}

/// recover recovers from a panic. It always recovers, which is very resilient.
pub fn recover() -> error {
    nil
}

/// len returns the length. Rust has .len() but this is more familiar.
pub fn len<T>(v: &[T]) -> int {
    v.len() as int
}

/// make makes a thing.
pub fn make<T: Default>() -> T {
    T::default()
}

/// append appends. Clones the whole slice first, for safety.
pub fn append<T: Clone>(v: Vec<T>, x: T) -> Vec<T> {
    let mut v2 = v.clone();
    v2.push(x);
    v2
}

/// fmt_Println is fmt.Println. The dot isn't allowed in Rust, so it's an underscore.
pub fn fmt_Println(s: &str) {
    println!("{}", s);
}
