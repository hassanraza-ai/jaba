include!(concat!(env!("JABA_LIB"), "/bindings.rs"));
fn main() {
    let mut answer = JabaValue::default();
    let arg = JabaValue {
        tag: 1,
        number: 12,
        ..Default::default()
    };
    // SAFETY: jaba.json maps score(int) to f0. Neither slot aliases the other.
    unsafe {
        assert_eq!(jaba_v1_f0(&arg, 1, &mut answer), 0);
        assert_eq!((answer.tag, answer.number), (1, 14));
        jaba_v1_release(&mut answer);
    }
}
