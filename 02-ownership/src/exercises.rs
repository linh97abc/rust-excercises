//! Bài tập bài 02. Thay mỗi `todo!()` bằng code của bạn, rồi chạy:
//!
//!     cargo test -p ownership                # chạy tất cả
//!     cargo test -p ownership last_word      # chỉ chạy test có tên chứa "last_word"
//!
//! Ràng buộc: chỉ dùng kiến thức của bài 01 và 02. Chưa dùng Vec, và không dùng các method
//! làm sẵn việc của đề bài (như `.reverse()`, `.split_whitespace()`, `.count()`, `.rev()` trên chuỗi).
//! Được dùng: `.len()`, `.as_bytes()`, `.chars()`, `String::from`, `.push_str()`, `.push()`,
//! `format!`, và `xs.swap(i, j)` (đổi chỗ hai phần tử của slice).
//!
//! Đề bài đã cố định chữ ký hàm. Hãy để ý mỗi tham số là owner (`String`), mượn đọc
//! (`&str`, `&[i32]`) hay mượn sửa (`&mut ...`): đó chính là nội dung của bài này.

// Tắt cảnh báo "tham số chưa dùng" khi bài còn là todo!(). Làm xong thì có thể xoá dòng này.
#![allow(unused_variables, dead_code)]

/// Bài 1: Tăng giá trị mà `x` trỏ tới thêm 1.
pub fn add_one(x: &mut i32) {
    *x += 1;
}

/// Bài 2: Đếm số phần tử chẵn trong slice.
pub fn count_even(xs: &[i32]) -> usize {
    let mut count = 0usize;
    for &i in xs {
        if i % 2 == 0 {
            count += 1;
        }
    }

    count
}

/// Bài 3: Sửa tại chỗ mọi phần tử về khoảng [lo, hi]:
/// nhỏ hơn lo thì thành lo, lớn hơn hi thì thành hi. Giả sử lo <= hi.
pub fn clamp_all(xs: &mut [i32], lo: i32, hi: i32) {
    for i in xs {
        if *i < lo {
            *i = lo;
        } else if *i > hi {
            *i = hi;
        }
    }
}

/// Bài 4: Đếm số lần ký tự `c` xuất hiện trong chuỗi `s`.
/// Chú ý: `c` có thể là ký tự tiếng Việt chiếm nhiều byte.
pub fn count_char(s: &str, c: char) -> usize {
    let mut count = 0usize;

    for i in s.chars() {
        if i == c {
            count += 1;
        }
    }

    count
}

/// Bài 5: Tạo lời chào "Xin chào, <name>!" dưới dạng một String mới.
/// Ví dụ make_greeting("An") == "Xin chào, An!".
pub fn make_greeting(name: &str) -> String {
    format!("Xin chào, {}!", name)
}

/// Bài 6: Nhận quyền sở hữu `s`, nối thêm "!" vào cuối, rồi trả quyền sở hữu lại.
/// Gợi ý: tham số có thể khai báo `mut` giống bài 01.
pub fn exclaim(mut s: String) -> String {
    s.push_str("!");
    s
}

/// Bài 7: Giống bài 6 nhưng mượn để sửa: nối thêm "!" vào cuối `s` mà không lấy quyền sở hữu.
/// So sánh chữ ký của bài 6 và bài 7: người gọi viết khác nhau thế nào? (xem test)
pub fn exclaim_in_place(s: &mut String) {
    s.push_str("!");
}

/// Bài 8: Trả về từ cuối cùng của `s`, tức phần đứng sau dấu cách cuối cùng.
/// Không có dấu cách thì trả về cả chuỗi. Ví dụ last_word("xin chào bạn") == "bạn".
/// Kết quả phải là một slice của `s`, không phải String mới.
/// Gợi ý: xem `first_word` trong main.rs, rồi duyệt chỉ số ngược bằng `(0..n).rev()`.
pub fn last_word(s: &str) -> &str {
    let bytes = s.as_bytes(); // &[u8]: nhìn chuỗi như một mảng byte

    for i in (0..bytes.len()).rev() {
        if bytes[i] == b' ' {
            // b' ' là byte của dấu cách (u8), giống ' ' trong C
            return &s[i + 1..];
        }
    }

    s
}

/// Bài 9: Đảo ngược slice tại chỗ, không dùng `.reverse()`.
/// Ví dụ [1, 2, 3] thành [3, 2, 1].
pub fn reverse_in_place(xs: &mut [i32]) {
    let n = xs.len();
    for i in 0..n / 2 {
        xs.swap(i, n - 1 - i);
    }
}

/// Bài 10 (khó hơn): Chuỗi ASCII `s` có phải palindrome không (đọc xuôi và ngược như nhau)?
/// Phân biệt chữ hoa chữ thường, chuỗi rỗng được coi là palindrome.
/// Gợi ý: `s.as_bytes()` cho bạn một `&[u8]` để so sánh từng cặp byte.
pub fn is_palindrome(s: &str) -> bool {
    let xs = s.as_bytes();
    let n = xs.len();
    
    for i in 0..n / 2 {
        if xs[i] != xs[n-1-i] {
            return false;
        }
        
    }

    true
}

/// Bài 11 (khó hơn): Dồn mọi số 0 về cuối slice, giữ nguyên thứ tự của các số khác 0.
/// Sửa tại chỗ, không tạo mảng phụ. Ví dụ [0, 1, 0, 3, 12] thành [1, 3, 12, 0, 0].
pub fn move_zeros_to_end(xs: &mut [i32]) {
    let mut w = 0;
    for r in 0..xs.len() {
        if xs[r] != 0 {
            xs.swap(w, r);
            w += 1;
        }
    }
}

// ─────────────────────────────────────────────────────────────────────────────
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add_one() {
        let mut x = 5;
        add_one(&mut x);
        add_one(&mut x);
        assert_eq!(x, 7);

        let mut y = -1;
        add_one(&mut y);
        assert_eq!(y, 0);
    }

    #[test]
    fn test_count_even() {
        assert_eq!(count_even(&[1, 2, 3, 4, 6]), 3);
        assert_eq!(count_even(&[-2, -1, 0]), 2); // số âm và số 0 cũng có thể chẵn
        assert_eq!(count_even(&[1, 3, 5]), 0);
        assert_eq!(count_even(&[]), 0);

        let arr = [2, 4, 5, 8, 10];
        assert_eq!(count_even(&arr[1..4]), 2); // chỉ xét [4, 5, 8]
    }

    #[test]
    fn test_clamp_all() {
        let mut xs = [-5, 0, 5, 10, 15];
        clamp_all(&mut xs, 0, 10);
        assert_eq!(xs, [0, 0, 5, 10, 10]);

        let mut ys = [1, 100, -100];
        clamp_all(&mut ys[1..], -1, 1); // chỉ sửa phần [100, -100]
        assert_eq!(ys, [1, 1, -1]);

        let mut empty: [i32; 0] = [];
        clamp_all(&mut empty, 0, 1);
    }

    #[test]
    fn test_count_char() {
        assert_eq!(count_char("hello", 'l'), 2);
        assert_eq!(count_char("hello", 'z'), 0);
        assert_eq!(count_char("", 'a'), 0);
        assert_eq!(count_char("Tiếng Việt", 'ệ'), 1);
        assert_eq!(count_char("bà bá bả", 'à'), 1);
        assert_eq!(count_char("🦀🦀 crab", '🦀'), 2);
    }

    #[test]
    fn test_make_greeting() {
        assert_eq!(make_greeting("An"), "Xin chào, An!");
        assert_eq!(make_greeting("thế giới"), "Xin chào, thế giới!");
        assert_eq!(make_greeting(""), "Xin chào, !");

        let name = String::from("Bình");
        assert_eq!(make_greeting(&name), "Xin chào, Bình!"); // &String tự chuyển thành &str
        assert_eq!(name, "Bình"); // name vẫn dùng được vì chỉ bị mượn
    }

    #[test]
    fn test_exclaim() {
        let s = String::from("hi");
        let s = exclaim(s); // s cũ bị move vào hàm, rồi nhận lại kết quả
        assert_eq!(s, "hi!");
        assert_eq!(exclaim(String::new()), "!");
    }

    #[test]
    fn test_exclaim_in_place() {
        let mut s = String::from("hi");
        exclaim_in_place(&mut s); // s chỉ bị mượn, vẫn là owner
        exclaim_in_place(&mut s);
        assert_eq!(s, "hi!!");
    }

    #[test]
    fn test_last_word() {
        assert_eq!(last_word("xin chào bạn"), "bạn");
        assert_eq!(last_word("hello"), "hello");
        assert_eq!(last_word("a b"), "b");
        assert_eq!(last_word("kết thúc "), ""); // sau dấu cách cuối không còn gì
        assert_eq!(last_word(""), "");

        let s = String::from("một hai");
        let w = last_word(&s);
        assert_eq!(w, "hai");
    }

    #[test]
    fn test_reverse_in_place() {
        let mut a = [1, 2, 3, 4, 5];
        reverse_in_place(&mut a);
        assert_eq!(a, [5, 4, 3, 2, 1]);

        let mut b = [1, 2];
        reverse_in_place(&mut b);
        assert_eq!(b, [2, 1]);

        let mut c = [7];
        reverse_in_place(&mut c);
        assert_eq!(c, [7]);

        // Bẫy: slice rỗng. Nếu bạn tính `xs.len() - 1` thì 0 - 1 sẽ tràn usize và panic.
        let mut empty: [i32; 0] = [];
        reverse_in_place(&mut empty);

        let mut d = [1, 2, 3, 4, 5, 6];
        reverse_in_place(&mut d[1..5]); // chỉ đảo đoạn giữa
        assert_eq!(d, [1, 5, 4, 3, 2, 6]);
    }

    #[test]
    fn test_is_palindrome() {
        assert!(is_palindrome("racecar"));
        assert!(is_palindrome("abba"));
        assert!(is_palindrome("a"));
        assert!(is_palindrome(""));
        assert!(!is_palindrome("ab"));
        assert!(!is_palindrome("abca"));
        assert!(!is_palindrome("Aa")); // phân biệt hoa thường
    }

    #[test]
    fn test_move_zeros_to_end() {
        let mut a = [0, 1, 0, 3, 12];
        move_zeros_to_end(&mut a);
        assert_eq!(a, [1, 3, 12, 0, 0]);

        let mut b = [0, 0, 1];
        move_zeros_to_end(&mut b);
        assert_eq!(b, [1, 0, 0]);

        let mut c = [1, 2, 3];
        move_zeros_to_end(&mut c);
        assert_eq!(c, [1, 2, 3]);

        let mut d = [0, 0];
        move_zeros_to_end(&mut d);
        assert_eq!(d, [0, 0]);

        let mut e = [-1, 0, -2, 0, 0, 5];
        move_zeros_to_end(&mut e);
        assert_eq!(e, [-1, -2, 5, 0, 0, 0]);

        let mut empty: [i32; 0] = [];
        move_zeros_to_end(&mut empty);
    }
}
