//! Bài tập bài 04. Thay mỗi `todo!()` bằng code của bạn, rồi chạy:
//!
//!     cargo test -p collections                 # chạy tất cả
//!     cargo test -p collections first_n_chars   # chỉ chạy test có tên chứa "first_n_chars"
//!
//! Ràng buộc: chỉ dùng kiến thức của bài 01 đến 04. Chưa dùng toán tử `?` (bài 05) và các
//! method nhận closure hoặc biến đổi iterator như `.map()`, `.filter()`, `.collect()`,
//! `.sum()`, `.max()`, `.fold()` (bài 07). Hãy tự viết vòng `for`: đó là nội dung của bài này.
//!
//! Được dùng:
//!
//! ```text
//! Vec:     Vec::new, vec!, with_capacity, push, pop, len, is_empty, get, contains, insert,
//!          remove, extend, extend_from_slice, copy_from_slice, sort, join, slice &v[a..b]
//! String:  String::new, push, push_str, format!, len, chars, char_indices, split_whitespace,
//!          trim, trim_matches, to_lowercase, to_uppercase, chars().count(), chars().rev()
//! HashMap: new, insert, get, get_mut, contains_key, remove, len, keys, entry, or_insert,
//!          or_default, duyệt bằng `for (k, v) in &map`
//! ```
//!
//! KHÔNG dùng `.rotate_left()` / `.rotate_right()` ở bài 3 và `.sort()` ở bài 4 (đó chính là đề bài).
//!
//! Đề bài đã cố định các kiểu dữ liệu và chữ ký hàm. Bạn chỉ viết phần thân.

// Tắt cảnh báo "chưa dùng" khi bài còn là todo!(). Làm xong thì có thể xoá dòng này.
#![allow(unused_variables, dead_code)]

use std::collections::HashMap;

// ═════════════════════════════════════════════════════════════════════════════
// Phần A: Vec
// ═════════════════════════════════════════════════════════════════════════════

/// Bài 1: Tổng cộng dồn (prefix sum). Phần tử thứ i của kết quả là tổng xs[0] + ... + xs[i].
/// Ví dụ [1, 2, 3, 4] -> [1, 3, 6, 10]. Slice rỗng thì trả về Vec rỗng.
pub fn running_sum(xs: &[i64]) -> Vec<i64> {
    let mut v = Vec::with_capacity(xs.len()); // giống reserve, chỉ để tránh cấp phát lại
    let mut acc = 0;
    for &x in xs {
        acc += x;
        v.push(acc);
    }
    v
}

/// Bài 2: Bỏ các phần tử trùng, GIỮ THỨ TỰ xuất hiện lần đầu.
/// Ví dụ [3, 1, 3, 2, 1] -> [3, 1, 2].
/// Chú ý: `sort()` rồi `dedup()` sẽ cho [1, 2, 3], sai thứ tự.
pub fn unique_in_order(xs: &[i32]) -> Vec<i32> {
    let mut v = Vec::with_capacity(xs.len()); // giống reserve, chỉ để tránh cấp phát lại

    for &x in xs {
        if !v.contains(&x) {
            v.push(x);
        }
    }
    v
}

/// Bài 3: Xoay sang trái `k` bước, sửa tại chỗ.
/// Ví dụ [1, 2, 3, 4, 5] xoay trái 2 -> [3, 4, 5, 1, 2].
/// `k` có thể lớn hơn độ dài (xoay 7 bước 5 phần tử = xoay 2 bước), và slice có thể rỗng.
/// Nghĩ xem với k = 1_000_000_000, cách "xoay từng bước một" chạy bao lâu.
///
/// Chú ý kiểu tham số là `&mut [i32]`, không phải `&mut Vec<i32>`: chỉ đổi chỗ phần tử,
/// không thêm bớt, nên mượn slice là đủ (clippy sẽ nhắc nếu bạn viết `&mut Vec`).
/// Test truyền `&mut v` với `v: Vec<i32>` vẫn được nhờ deref coercion.
/// Gợi ý: dựng kết quả trong một Vec mới, rồi chép ngược vào bằng `v.copy_from_slice(&moi)`.
pub fn rotate_left(v: &mut [i32], k: usize) {
    let n = v.len();
    if n == 0 {
        return; // slice rỗng: không có gì để xoay, và tránh k % 0
    }

    let k = k % n;
    if k == 0 {
        return; // xoay bội số của n bước = giữ nguyên
    }

    let mut moi = Vec::with_capacity(n);
    moi.extend_from_slice(&v[k..]);
    moi.extend_from_slice(&v[..k]);
    v.copy_from_slice(&moi);
}

/// Bài 4: Trộn hai slice ĐÃ SẮP XẾP tăng dần thành một Vec sắp xếp tăng dần (bước "merge"
/// của merge sort). Giữ cả các phần tử trùng. Không dùng `sort()`: chỉ duyệt mỗi slice một lần.
/// Ví dụ [1, 4, 7] và [2, 4, 5, 9] -> [1, 2, 4, 4, 5, 7, 9].
pub fn merge_sorted(a: &[i32], b: &[i32]) -> Vec<i32> {
    let mut res = Vec::with_capacity(a.len() + b.len());

    let mut i = 0;
    let mut j = 0;

    while (i < a.len()) && (j < b.len()) {
        if a[i] <= b[j] {
            res.push(a[i]);
            i += 1;
        } else {
            res.push(b[j]);
            j += 1;
        }
    }

    res.extend_from_slice(&a[i..]);
    res.extend_from_slice(&b[j..]);

    res
}

// ═════════════════════════════════════════════════════════════════════════════
// Phần B: String và UTF-8
// ═════════════════════════════════════════════════════════════════════════════

/// Bài 5: Đảo thứ tự các từ. Từ là các đoạn cách nhau bởi khoảng trắng (một hay nhiều).
/// Kết quả nối các từ bằng đúng MỘT dấu cách, không có khoảng trắng thừa ở hai đầu.
/// Ví dụ "  một   hai ba " -> "ba hai một".
pub fn reverse_words(s: &str) -> String {
    let mut res = String::new();
    for w in s.split_whitespace().rev() {
        res.push_str(w);
        res.push(' ');
    }
    res.pop();

    res
}

/// Bài 6: Trả về `n` KÝ TỰ đầu tiên của `s` dưới dạng slice (không tạo String mới).
/// Nếu `s` có ít hơn `n` ký tự thì trả về cả `s`.
/// Ví dụ ("Tiếng Việt", 3) -> "Tiế".
/// Bẫy: `&s[..n]` cắt theo BYTE, không phải theo ký tự. Thử xem nó panic thế nào.
/// Gợi ý: `char_indices()` cho bạn vị trí byte nơi mỗi ký tự bắt đầu.
pub fn first_n_chars(s: &str, n: usize) -> &str {
    for (i, (byte_index, _)) in s.char_indices().enumerate() {
        if i == n {
            return &s[..byte_index];
        }
    }

    s
}

/// Bài 7: Viết hoa chữ cái đầu của mỗi từ, giữ nguyên mọi thứ khác (kể cả khoảng trắng).
/// Một ký tự là "đầu từ" nếu nó đứng đầu chuỗi hoặc đứng ngay sau một khoảng trắng
/// (`char::is_whitespace`). Ví dụ "xin chào  đà nẵng" -> "Xin Chào  Đà Nẵng".
/// Bẫy: `char::to_uppercase()` không trả về một `char`. Đọc lại phần 7 của demo.
pub fn capitalize_words(s: &str) -> String {
    let mut res = String::new();
    let mut at_word_start = true;

    for ch in s.chars() {
        if at_word_start {
            res.extend(ch.to_uppercase());
        } else {
            res.push(ch);
        }
        at_word_start = ch.is_whitespace();
    }

    res
}

/// Bài 8: Nén chuỗi kiểu run-length: mỗi dãy ký tự giống nhau liên tiếp được viết thành
/// ký tự đó kèm số lần lặp. Dãy dài 1 thì chỉ viết ký tự, không viết "1".
/// Ví dụ "aaabcc" -> "a3bc2", "ơơơ" -> "ơ3", "aabbaa" -> "a2b2a2".
/// Gợi ý: giữ ký tự đang đếm trong một biến `Option<char>` (chuỗi rỗng thì chưa có ký tự nào).
pub fn compress(s: &str) -> String {
    fn push_run(out: &mut String, ch: char, count: usize) {
        out.push(ch);
        if count > 1 {
            out.push_str(&count.to_string());
        }
    }

    let mut res = String::new();
    let mut key: Option<char> = None;
    let mut count = 0;

    for ch in s.chars() {
        if key == Some(ch) {
            count += 1;
        } else {
            if let Some(k) = key {
                push_run(&mut res, k, count); // kết thúc dãy cũ
            }
            key = Some(ch); // bắt đầu dãy mới bằng ch
            count = 1;
        }
    }

    if let Some(k) = key {
        push_run(&mut res, k, count); // dãy cuối cùng
    }

    res
}

// ═════════════════════════════════════════════════════════════════════════════
// Phần C: HashMap
// ═════════════════════════════════════════════════════════════════════════════

/// Bài 9: Đếm số lần xuất hiện của mỗi từ, KHÔNG phân biệt hoa thường.
/// Từ là các đoạn cách nhau bởi khoảng trắng, đã bỏ các dấu câu `. , ! ?` ở hai đầu và
/// chuyển thành chữ thường. Đoạn nào sau khi bỏ dấu câu mà rỗng thì không tính.
/// Ví dụ "Rust, rust! RUST." -> {"rust": 3}.
pub fn word_frequency(text: &str) -> HashMap<String, usize> {
    let mut res = HashMap::new();

    for piece in text.split_whitespace() {
        let word = piece.trim_matches(['.', ',', '!', '?']);
        if !word.is_empty() {
            *res.entry(word.to_lowercase()).or_insert(0) += 1;
        }
    }

    res
}

/// Bài 10: Ký tự xuất hiện nhiều nhất, bỏ qua khoảng trắng. Không có ký tự nào thì None.
/// Nếu nhiều ký tự cùng số lần nhiều nhất, chọn ký tự XUẤT HIỆN TRƯỚC trong chuỗi.
/// Ví dụ "abcabc" -> 'a', "bbaa" -> 'b'.
/// Bẫy: nếu test lúc qua lúc không, hãy nhớ lại thứ tự duyệt của HashMap.
pub fn most_frequent_char(s: &str) -> Option<char> {
    // Bước 1: đếm, bỏ qua khoảng trắng
    let mut freq = HashMap::new();
    for ch in s.chars() {
        if !ch.is_whitespace() {
            *freq.entry(ch).or_insert(0) += 1;
        }
    }

    // Bước 2: duyệt lại CHUỖI (không duyệt map) để giữ thứ tự xuất hiện
    let mut best = None;
    let mut best_count = 0;
    for ch in s.chars() {
        if let Some(&count) = freq.get(&ch)
            && count > best_count
        {
            best = Some(ch);
            best_count = count;
        }
    }

    best
}

/// Bài 11: Nhóm các từ theo độ dài, tính bằng số KÝ TỰ (không phải số byte).
/// Trong mỗi nhóm, giữ thứ tự xuất hiện trong `words`.
/// Ví dụ ["a", "bb", "ăn", "d"] -> {1: ["a", "d"], 2: ["bb", "ăn"]}.
/// Map trả về sở hữu dữ liệu của nó, nên giá trị là Vec<String> chứ không phải Vec<&str>.
pub fn group_by_length(words: &[&str]) -> HashMap<usize, Vec<String>> {
    let mut res = HashMap::new();

    for &w in words {
        let len = w.chars().count();
        res.entry(len).or_insert(Vec::new()).push(String::from(w));
    }

    res
}

// ═════════════════════════════════════════════════════════════════════════════
// Phần D: Tổng hợp: quản lý kho hàng
// ═════════════════════════════════════════════════════════════════════════════

#[derive(Debug, PartialEq)]
pub enum InventoryError {
    NotFound,                // không có mặt hàng này trong kho
    NotEnough { have: u32 }, // không đủ hàng, kèm số lượng hiện có
}

// `Default` là một trait (bài 06): `Inventory::default()` tạo kho với HashMap rỗng.
// Derive ở đây chỉ để clippy không nhắc. Bạn vẫn tự viết `new()`.
#[derive(Debug, Default)]
pub struct Inventory {
    // Field private: bên ngoài chỉ thao tác qua các method. Bất biến cần giữ:
    // KHÔNG BAO GIỜ có mặt hàng với số lượng 0 trong map.
    items: HashMap<String, u32>,
}

impl Inventory {
    /// Bài 12a: Kho rỗng.
    pub fn new() -> Self {
        Inventory {
            items: HashMap::new(),
        }
    }

    /// Bài 12b: Nhập thêm `qty` đơn vị hàng `name`. Nhập 0 thì không làm gì (không tạo mặt hàng).
    pub fn add(&mut self, name: &str, qty: u32) {
        if qty == 0 {
            return;
        }

        *self.items.entry(String::from(name)).or_insert(0) += qty;
    }

    /// Bài 12c: Số lượng hiện có của `name`, không có thì 0.
    pub fn quantity(&self, name: &str) -> u32 {
        match self.items.get(name) {
            Some(qty) => *qty,
            None => 0,
        }
    }

    /// Bài 12d: Xuất `qty` đơn vị hàng `name`, thành công thì trả về số lượng CÒN LẠI.
    /// Không có mặt hàng: Err(NotFound). Không đủ: Err(NotEnough { have }) và kho không đổi.
    /// Còn lại 0 thì xoá mặt hàng khỏi kho (giữ bất biến ở trên).
    pub fn remove(&mut self, name: &str, qty: u32) -> Result<u32, InventoryError> {
        if let Some(s) = self.items.get_mut(name) {
            if *s >= qty {
                *s -= qty;
                let left = *s; // chép ra u32, từ đây không dùng `s` nữa

                if left == 0 {
                    self.items.remove(name);
                }
                return Ok(left);
            } else {
                return Err(InventoryError::NotEnough { have: *s });
            }
        }

        Err(InventoryError::NotFound)
    }

    /// Bài 12e: Số loại mặt hàng đang có trong kho.
    pub fn kinds(&self) -> usize {
        self.items.len()
    }

    /// Bài 12f: Tổng số đơn vị hàng trong kho (mọi mặt hàng cộng lại).
    pub fn total(&self) -> u32 {
        let mut sum = 0;
        for qty in self.items.values() {
            sum += qty;
        }

        sum
    }

    /// Bài 12g: Báo cáo, mỗi dòng dạng "tên: số lượng", sắp xếp theo TÊN tăng dần.
    /// Ví dụ ["cam: 5", "táo: 3"].
    /// Bẫy: sort các dòng đã format khác với sort theo tên. Xem test có "apple" và "apple pie".
    pub fn report(&self) -> Vec<String> {
        let mut pairs = Vec::new();
        for pair in &self.items {
            pairs.push(pair); // (&String, &u32)
        }
        pairs.sort();

        let mut res = Vec::new();

        for (name, qty) in pairs {
            res.push(format!("{name}: {qty}"));
        }

        res
    }
}

// ─────────────────────────────────────────────────────────────────────────────
#[cfg(test)]
mod tests {
    use super::*;

    // HashMap::from([(k, v), ...]) tạo map từ một mảng các cặp, giống dict literal của Python.
    #[test]
    fn test_running_sum() {
        assert_eq!(running_sum(&[1, 2, 3, 4]), vec![1, 3, 6, 10]);
        assert_eq!(running_sum(&[5]), vec![5]);
        assert_eq!(running_sum(&[3, -3, 3, -3]), vec![3, 0, 3, 0]);
        assert_eq!(running_sum(&[]), Vec::<i64>::new());
    }

    #[test]
    fn test_unique_in_order() {
        assert_eq!(unique_in_order(&[3, 1, 3, 2, 1]), vec![3, 1, 2]);
        assert_eq!(unique_in_order(&[1, 1, 1]), vec![1]);
        assert_eq!(unique_in_order(&[5, 4, 3]), vec![5, 4, 3]);
        assert_eq!(unique_in_order(&[]), Vec::<i32>::new());
    }

    #[test]
    fn test_rotate_left() {
        let mut v = vec![1, 2, 3, 4, 5];
        rotate_left(&mut v, 2);
        assert_eq!(v, vec![3, 4, 5, 1, 2]);

        let mut v = vec![1, 2, 3, 4, 5];
        rotate_left(&mut v, 0);
        assert_eq!(v, vec![1, 2, 3, 4, 5]);

        let mut v = vec![1, 2, 3, 4, 5];
        rotate_left(&mut v, 5);
        assert_eq!(v, vec![1, 2, 3, 4, 5]);

        let mut v = vec![1, 2, 3, 4, 5];
        rotate_left(&mut v, 7); // = xoay 2
        assert_eq!(v, vec![3, 4, 5, 1, 2]);

        let mut v = vec![1, 2, 3];
        rotate_left(&mut v, 1_000_000_000); // 1_000_000_000 % 3 == 1, phải chạy ngay lập tức
        assert_eq!(v, vec![2, 3, 1]);

        let mut v: Vec<i32> = vec![];
        rotate_left(&mut v, 3); // bẫy: Vec rỗng, đừng chia cho 0
        assert_eq!(v, Vec::<i32>::new());
    }

    #[test]
    fn test_merge_sorted() {
        assert_eq!(
            merge_sorted(&[1, 4, 7], &[2, 4, 5, 9]),
            vec![1, 2, 4, 4, 5, 7, 9]
        );
        assert_eq!(merge_sorted(&[], &[1, 2]), vec![1, 2]);
        assert_eq!(merge_sorted(&[1, 2], &[]), vec![1, 2]);
        assert_eq!(merge_sorted(&[], &[]), Vec::<i32>::new());
        assert_eq!(merge_sorted(&[1, 2, 3], &[10, 20]), vec![1, 2, 3, 10, 20]);
        assert_eq!(merge_sorted(&[-5, 0], &[-5, -1, 8]), vec![-5, -5, -1, 0, 8]);
    }

    #[test]
    fn test_reverse_words() {
        assert_eq!(reverse_words("hello world"), "world hello");
        assert_eq!(reverse_words("  một   hai ba "), "ba hai một");
        assert_eq!(reverse_words("rust"), "rust");
        assert_eq!(reverse_words(""), "");
        assert_eq!(reverse_words("   "), "");
    }

    #[test]
    fn test_first_n_chars() {
        assert_eq!(first_n_chars("hello", 2), "he");
        assert_eq!(first_n_chars("Tiếng Việt", 3), "Tiế"); // "Tiế" dài 3 ký tự nhưng 5 byte
        assert_eq!(first_n_chars("Tiếng Việt", 7), "Tiếng V");
        assert_eq!(first_n_chars("🦀🦀🦀", 2), "🦀🦀");
        assert_eq!(first_n_chars("abc", 3), "abc");
        assert_eq!(first_n_chars("abc", 10), "abc");
        assert_eq!(first_n_chars("abc", 0), "");
        assert_eq!(first_n_chars("", 5), "");
    }

    #[test]
    fn test_capitalize_words() {
        assert_eq!(capitalize_words("hello world"), "Hello World");
        assert_eq!(capitalize_words("xin chào  đà nẵng"), "Xin Chào  Đà Nẵng");
        assert_eq!(capitalize_words("  hai đầu  "), "  Hai Đầu  "); // giữ nguyên khoảng trắng
        assert_eq!(capitalize_words("rUST đã Viết Hoa"), "RUST Đã Viết Hoa"); // không đổi phần còn lại
        assert_eq!(capitalize_words("123 abc"), "123 Abc"); // chữ số không có chữ hoa
        assert_eq!(capitalize_words("ßtraße"), "SStraße"); // bẫy: một ký tự thành hai
        assert_eq!(capitalize_words(""), "");
    }

    #[test]
    fn test_compress() {
        assert_eq!(compress("aaabcc"), "a3bc2");
        assert_eq!(compress("abc"), "abc");
        assert_eq!(compress("aabbaa"), "a2b2a2"); // cùng ký tự nhưng không liên tiếp
        assert_eq!(compress("ơơơ"), "ơ3");
        assert_eq!(compress("zzzzzzzzzzzz"), "z12");
        assert_eq!(compress("x"), "x");
        assert_eq!(compress(""), "");
    }

    #[test]
    fn test_word_frequency() {
        assert_eq!(
            word_frequency("Rust, rust! RUST."),
            HashMap::from([(String::from("rust"), 3)])
        );
        assert_eq!(
            word_frequency("Xin chào, xin CHÀO bạn"),
            HashMap::from([
                (String::from("xin"), 2),
                (String::from("chào"), 2),
                (String::from("bạn"), 1),
            ])
        );
        assert_eq!(word_frequency(""), HashMap::new());
        // bẫy: "..." và "!" thành chuỗi rỗng sau khi bỏ dấu câu, không được đếm
        assert_eq!(
            word_frequency("  ... a ! A?  "),
            HashMap::from([(String::from("a"), 2)])
        );
    }

    #[test]
    fn test_most_frequent_char() {
        assert_eq!(most_frequent_char("hello"), Some('l'));
        assert_eq!(most_frequent_char("aabbb"), Some('b'));
        assert_eq!(most_frequent_char("a b a"), Some('a'));
        assert_eq!(most_frequent_char("ừ ừ ư"), Some('ừ'));
        assert_eq!(most_frequent_char(""), None);
        assert_eq!(most_frequent_char("   "), None);
        // Hoà nhau: chọn ký tự xuất hiện trước. Chạy lại vài lần để chắc là không ăn may.
        assert_eq!(most_frequent_char("abcabc"), Some('a'));
        assert_eq!(most_frequent_char("bbaa"), Some('b'));
        assert_eq!(most_frequent_char("zyxwvutsrq"), Some('z'));
    }

    #[test]
    fn test_group_by_length() {
        assert_eq!(
            group_by_length(&["a", "bb", "ăn", "d"]),
            HashMap::from([
                (1, vec![String::from("a"), String::from("d")]),
                (2, vec![String::from("bb"), String::from("ăn")]), // "ăn" là 2 ký tự, 3 byte
            ])
        );
        assert_eq!(
            group_by_length(&["một", "hai", "ba", "bốn", "🦀"]),
            HashMap::from([
                (
                    3,
                    vec![
                        String::from("một"),
                        String::from("hai"),
                        String::from("bốn")
                    ]
                ),
                (2, vec![String::from("ba")]),
                (1, vec![String::from("🦀")]),
            ])
        );
        assert_eq!(group_by_length(&[]), HashMap::new());
    }

    #[test]
    fn test_inventory_add_and_quantity() {
        let mut inv = Inventory::new();
        assert_eq!(inv.kinds(), 0);
        assert_eq!(inv.total(), 0);
        assert_eq!(inv.quantity("táo"), 0);

        inv.add("táo", 3);
        inv.add("cam", 5);
        inv.add("táo", 2); // cộng dồn
        assert_eq!(inv.quantity("táo"), 5);
        assert_eq!(inv.quantity("cam"), 5);
        assert_eq!(inv.kinds(), 2);
        assert_eq!(inv.total(), 10);

        inv.add("ổi", 0); // nhập 0: không tạo mặt hàng
        assert_eq!(inv.kinds(), 2);
        assert_eq!(inv.quantity("ổi"), 0);
    }

    #[test]
    fn test_inventory_remove() {
        let mut inv = Inventory::new();
        inv.add("táo", 5);

        assert_eq!(inv.remove("cam", 1), Err(InventoryError::NotFound));
        assert_eq!(inv.remove("táo", 2), Ok(3));
        assert_eq!(
            inv.remove("táo", 4),
            Err(InventoryError::NotEnough { have: 3 })
        );
        assert_eq!(inv.quantity("táo"), 3); // xuất thất bại thì kho không đổi

        assert_eq!(inv.remove("táo", 3), Ok(0));
        assert_eq!(inv.kinds(), 0); // hết hàng thì mặt hàng bị xoá
        assert_eq!(inv.remove("táo", 1), Err(InventoryError::NotFound));
        assert_eq!(inv.report(), Vec::<String>::new());
    }

    #[test]
    fn test_inventory_report() {
        let mut inv = Inventory::new();
        inv.add("táo", 3);
        inv.add("cam", 5);
        inv.add("chuối", 12);
        assert_eq!(inv.report(), vec!["cam: 5", "chuối: 12", "táo: 3"]);

        // bẫy: theo tên thì "apple" < "apple pie", nhưng ':' lớn hơn ' ' trong bảng mã,
        // nên sort các dòng đã format sẽ đặt "apple pie: 1" lên trước "apple: 3".
        let mut inv = Inventory::new();
        inv.add("apple pie", 1);
        inv.add("apple", 3);
        assert_eq!(inv.report(), vec!["apple: 3", "apple pie: 1"]);
    }
}
