/// Rust 所有権の基本を示す簡単な例です。
///
/// - `take_ownership` は `String` を受け取り所有権を奪います。
/// - `make_copy` は `i32` を受け取りますが、`Copy` 型なので所有権は移動しません。
/// - `calculate_length` は借用を使って `String` の長さを取得します。
/// - `append_world` は可変借用で文字列を変更します。

/// `String` の所有権を受け取り、その文字列の長さを返す。
pub fn take_ownership(s: String) -> usize {
    s.len()
}

/// `i32` は `Copy` トレイトを持っており、関数呼び出し後も元の値を使えます。
pub fn make_copy(x: i32) -> i32 {
    x + 1
}

/// 参照を使って `String` の長さを取得する。
/// この関数は所有権を奪わないので、呼び出し元は文字列を引き続き使用できます。
pub fn calculate_length(s: &String) -> usize {
    s.len()
}

/// 可変参照で文字列に " world" を追加する。
/// 所有権を移動せずに文字列を変更できます。
pub fn append_world(s: &mut String) {
    s.push_str(" world");
}

#[cfg(test)]
mod tests {
    use std::println;

    use super::*;

    #[test]
    fn ownership_moves_string() {
        let name = String::from("Alice");

        let length0 = calculate_length(&name);
        println!("Length of '{}' is {}", name, length0);

        // `take_ownership` に渡すと `name` の所有権は関数内に移動します。
        let length1 = take_ownership(name);

        assert_eq!(length1, 5);
        // `name` はここではもう使用できません。

        // println!("{}", name); // これはコンパイルエラーになります。
    }

    #[test]
    fn copy_does_not_move_integer() {
        let value = 10;

        let result = make_copy(value);

        assert_eq!(value, 10);
        assert_eq!(result, 11);
    }

    #[test]
    fn borrow_string_for_length() {
        let name = String::from("Bob");

        let length0 = calculate_length(&name);

        assert_eq!(length0, 3);
        assert_eq!(name, "Bob");
    }

    #[test]
    fn mutable_borrow_can_change_string() {
        let mut greeting = String::from("Hello");

        let length1 = append_world(&mut greeting);

        assert_eq!(greeting, "Hello world");
    }
}
