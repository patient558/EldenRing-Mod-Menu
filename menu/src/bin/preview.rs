fn main() {
    let dir = std::env::current_dir().unwrap_or_default();
    dinput8::preview(dir);
}
