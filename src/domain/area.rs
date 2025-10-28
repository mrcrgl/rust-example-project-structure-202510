pub trait Area {
    fn area(&self) -> f64;
}

pub trait Area2<T> {
    fn area(&self) -> T;
}
