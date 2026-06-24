mod miyuki_core;

#[cfg(test)]
mod logic_tests {
    use super::*;

    pub fn get_line_data() -> (usize, String){
        (10_usize, String::from("aa"))
    }

    #[test]
    fn capturing_logic_test() {
        assert_eq!((line_number, line_data), answer);
    }
}