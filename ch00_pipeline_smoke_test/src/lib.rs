// Proves the Docker + Cargo build/test pipeline is wired up correctly.
// Not a tutorial topic — see the ch0N_* crates for actual content.

#[cfg(test)]
mod tests {
    #[test]
    fn pipeline_is_wired_up() {
        assert_eq!(2 + 2, 4);
    }
}
