fn main() {
    // You can optionally experiment here.
}

#[cfg(test)]
mod tests {
    #[test]
    fn sizes() {
        // TODO: Replace each `???` with the size in bytes of the type.
        // `size_of::<T>()` returns how many bytes a value of type `T` needs.
        assert_eq!(size_of::<u8>(), 1);
        assert_eq!(size_of::<i32>(), 4);
        assert_eq!(size_of::<u64>(), 8);
        assert_eq!(size_of::<i128>(), 16);
        assert_eq!(size_of::<f32>(), 4);
        assert_eq!(size_of::<f64>(), 8);
        assert_eq!(size_of::<bool>(), 1);
        assert_eq!(size_of::<char>(), 4);
        assert_eq!(size_of::<()>(), 0);
        assert_eq!(size_of::<[u16; 10]>(), 20);
    }
}
