//! Bài tập bài 06. Thay mỗi `todo!()` bằng code của bạn, rồi chạy:
//!
//!     cargo test -p traits-generics              # chạy tất cả
//!     cargo test -p traits-generics stack        # chỉ chạy test có tên chứa "stack"
//!
//! Ràng buộc: chỉ dùng kiến thức của bài 01 đến 06. Chưa dùng closure (`|x| ...`) và các
//! method nhận closure như `.map()`, `.filter()`, `.sort_by(|a, b| ...)`, `.max_by_key()`,
//! `.collect()` (bài 07). Dùng vòng `for`, `while let`, `match`, `if let`, `?`.
//!
//! Được dùng:
//!
//! ```text
//! so sánh:  ==, <, >, cmp, Ordering::{Less, Equal, Greater}, then, reverse
//! Vec:      new, push, pop, last, len, is_empty, sort, truncate, iter, enumerate, for x in vec
//! str:      trim, trim_start, lines, split('.'), strip_prefix, chars().count(), parse::<T>,
//!           find(char::is_whitespace), to_string, push_str, format!, write!
//! Khác:     std::f64::consts::PI, f64::sqrt, std::ptr::eq (chỉ trong test)
//! ```
//!
//! `find(char::is_whitespace)` truyền TÊN một hàm có sẵn, không phải closure: được dùng.
//!
//! Đề bài đã cố định các kiểu dữ liệu và chữ ký hàm, kể cả lifetime. Bạn chỉ viết phần thân.
//! Với các khối `impl Trait for Kiểu`, chữ ký method đã có sẵn, bạn viết thân method.

// Tắt cảnh báo "chưa dùng" khi bài còn là todo!(). Làm xong thì có thể xoá dòng này.
#![allow(unused_variables, unused_imports, dead_code)]

use std::cmp::Ordering;
use std::f64::consts::PI;
use std::fmt;
use std::num::ParseIntError;
use std::ops::{Add, AddAssign, Mul, Neg, Sub};
use std::str::FromStr;

// ═════════════════════════════════════════════════════════════════════════════
// Phần A: trait cơ bản
// ═════════════════════════════════════════════════════════════════════════════

pub trait Shape {
    /// Tên hình, tiếng Việt, viết thường.
    fn name(&self) -> String;
    fn area(&self) -> f64;
    fn perimeter(&self) -> f64;

    /// Bài 2: method MẶC ĐỊNH. Viết thân hàm ngay trong trait, chỉ dùng ba method ở trên.
    /// Định dạng (diện tích và chu vi làm tròn 2 chữ số thập phân, xem `{:.2}` ở bài 01):
    ///
    /// ```text
    /// hình tròn: diện tích 3.14, chu vi 6.28
    /// ```
    ///
    /// Cả ba hình bên dưới đều dùng bản mặc định này, không hình nào ghi đè.
    fn describe(&self) -> String {
        format!("{}: diện tích {:.2}, chu vi {:.2}", 
                    self.name(),
                    self.area(),
                    self.perimeter())
    }
}

#[derive(Debug)]
pub struct Circle {
    pub radius: f64,
}

#[derive(Debug)]
pub struct Rectangle {
    pub width: f64,
    pub height: f64,
}

/// Tam giác cho bởi độ dài ba cạnh. Đề bảo đảm ba cạnh luôn tạo được tam giác.
#[derive(Debug)]
pub struct Triangle {
    pub a: f64,
    pub b: f64,
    pub c: f64,
}

// Bài 1: implement `Shape` cho ba hình.
//
// - Circle:    tên "hình tròn". Diện tích πr², chu vi 2πr (dùng hằng `PI`).
// - Rectangle: tên "hình vuông" nếu rộng bằng cao, ngược lại "hình chữ nhật".
// - Triangle:  tên "tam giác đều" nếu ba cạnh bằng nhau, "tam giác cân" nếu có đúng hai cạnh
//              bằng nhau (cặp nào cũng được), ngược lại "tam giác".
//              Diện tích theo công thức Heron: với p = nửa chu vi,
//              S = sqrt(p * (p - a) * (p - b) * (p - c)). Căn bậc hai: `x.sqrt()`.

impl Shape for Circle {
    fn name(&self) -> String {
        "hình tròn".to_string()
    }

    fn area(&self) -> f64 {
        self.radius * self.radius * PI
    }

    fn perimeter(&self) -> f64 {
        2f64 * PI * self.radius
    }
}

impl Shape for Rectangle {
    fn name(&self) -> String {
        if self.height == self.width {
            return "hình vuông".to_string();
        }

        "hình chữ nhật".to_string()
    }

    fn area(&self) -> f64 {
        self.height * self.width
    }

    fn perimeter(&self) -> f64 {
        2f64 * (self.height + self.width)
    }
}

impl Shape for Triangle {
    fn name(&self) -> String {
        if self.a == self.b || self.a == self.c {
            if self.b == self.c {
                return "tam giác đều".to_string();
            }

            return "tam giác cân".to_string();
        }

        if self.b == self.c {
            return "tam giác cân".to_string();
        }

        "tam giác".to_string()

    }

    fn area(&self) -> f64 {
        let p = self.perimeter() / 2.0;
        (p * (p - self.a) * (p - self.b) * (p - self.c)).sqrt()
    }

    fn perimeter(&self) -> f64 {
        self.a + self.b + self.c
    }
}

// ═════════════════════════════════════════════════════════════════════════════
// Phần B: hàm generic
// ═════════════════════════════════════════════════════════════════════════════

/// Bài 3: Tham chiếu tới phần tử lớn nhất, `None` nếu slice rỗng.
/// Có nhiều phần tử cùng lớn nhất thì trả về phần tử ĐẦU TIÊN trong số đó (test kiểm tra
/// bằng địa chỉ, không chỉ bằng giá trị).
///
/// Vì sao trả về `Option<&T>` chứ không phải `Option<T>`? Vì T có thể là String, không Copy:
/// không "lấy ra" được từ một slice đang mượn, chỉ trỏ tới được.
pub fn largest<T: PartialOrd>(items: &[T]) -> Option<&T> {
    let mut max = items.first()?;
    for i in items {
        if i > max {
            max = i;
        }
    }

    Some(max)
}

/// Bài 4: Bỏ các phần tử LIỀN NHAU bị trùng, giữ lại một. Phần tử trùng nhưng không liền nhau
/// thì giữ. Ví dụ [1, 1, 2, 2, 2, 1, 3, 3] -> [1, 2, 1, 3].
///
/// Kết quả là `Vec<T>` mới (sở hữu dữ liệu), nên phải sao chép phần tử từ slice ra: đó là lý do
/// cần bound `Clone`. Bound `PartialEq` để so sánh bằng `==`.
/// Gợi ý: `vec.last()` trả về `Option<&T>`, và hai `Option<&T>` so sánh được với nhau bằng `==`.
pub fn compress<T: PartialEq + Clone>(items: &[T]) -> Vec<T> {
    let mut v = items.to_vec();
    v.dedup();
    v
}

// ═════════════════════════════════════════════════════════════════════════════
// Phần C: struct generic
// ═════════════════════════════════════════════════════════════════════════════

/// Ngăn xếp (LIFO) chứa phần tử kiểu bất kỳ, bọc quanh một `Vec<T>`.
/// Field `items` để private: người dùng chỉ thao tác qua các method bên dưới.
#[derive(Debug)]
pub struct Stack<T> {
    items: Vec<T>,
}

/// Bài 5: Các method cơ bản. Đỉnh stack là CUỐI `Vec`.
impl<T> Stack<T> {
    pub fn new() -> Self {
        Stack {
            items: Vec::<T>::new()
        }
    }

    pub fn push(&mut self, item: T) {
        self.items.push(item);
    }

    /// Lấy phần tử ở đỉnh ra (chuyển ownership cho người gọi). Stack rỗng thì `None`.
    pub fn pop(&mut self) -> Option<T> {
        self.items.pop()
    }

    /// Xem phần tử ở đỉnh mà không lấy ra.
    pub fn peek(&self) -> Option<&T> {
        self.items.last()
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
}

/// Bài 5 (tiếp): method chỉ có khi T so sánh được. Gọi lại hàm `largest` của bài 3.
/// `Stack<Rectangle>` vẫn tạo được, nhưng không có `.max()`.
impl<T: PartialOrd> Stack<T> {
    pub fn max(&self) -> Option<&T> {
        largest(&self.items)
    }
}

// Có sẵn, không cần sửa. Clippy khuyên kiểu nào có `new()` không tham số thì nên có `Default`.
// Vì sao không `#[derive(Default)]`? Vì derive trên struct generic tự thêm bound `T: Default`,
// tức `Stack<Rectangle>::default()` sẽ không dùng được, dù stack rỗng chẳng cần T có default.
impl<T> Default for Stack<T> {
    fn default() -> Self {
        Self::new()
    }
}

/// Bài 6: In stack từ ĐÁY lên ĐỈNH, giữa các phần tử là ", ", bọc trong ngoặc vuông.
/// Mỗi phần tử in bằng Display của chính nó (`{}`), không phải Debug.
///
/// ```text
/// push 1, 2, 3          -> [1, 2, 3]
/// rỗng                  -> []
/// push "a", "b" (String)-> [a, b]
/// ```
///
/// Chỉ có `impl Display` khi T có Display: `Stack<Vec<i32>>` không in được bằng `{}`.
/// Gợi ý: xem `impl fmt::Display for Scores` ở phần 11 của main.rs.
impl<T: fmt::Display> fmt::Display for Stack<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[")?;
        for (i, s) in self.items.iter().enumerate() {
            write!(f, "{s}")?;

            if i != self.items.len() - 1 {
                write!(f, ", ")?;
            }
        }
        write!(f, "]")
    }
}

// ═════════════════════════════════════════════════════════════════════════════
// Phần D: trait chuẩn và toán tử
// ═════════════════════════════════════════════════════════════════════════════

/// Vector 2 chiều toạ độ nguyên. Đã derive Copy, nên `a + b` không làm mất `a`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Vec2 {
    pub x: i32,
    pub y: i32,
}

impl Vec2 {
    pub fn new(x: i32, y: i32) -> Self {
        Vec2 { x, y }
    }
}

// Bài 7: nạp chồng toán tử cho Vec2. Tất cả đều tính theo từng toạ độ.
//
//   a + b    a - b    -a    a * 3    3 * a    a += b
//
// `3 * a` cần impl `Mul<Vec2> for i32`, vì vế TRÁI là i32 (xem phần 8 của main.rs).

impl Add for Vec2 {
    type Output = Vec2;

    fn add(self, other: Vec2) -> Vec2 {
        Vec2 {
            x: self.x + other.x,
            y: self.y + other.y

        }
    }
}

impl Sub for Vec2 {
    type Output = Vec2;

    fn sub(self, other: Vec2) -> Vec2 {
        Vec2 {
            x: self.x - other.x,
            y: self.y - other.y

        }
    }
}

impl Neg for Vec2 {
    type Output = Vec2;

    fn neg(self) -> Vec2 {
        Vec2 {
            x: -self.x,
            y: -self.y

        }
    }
}

impl Mul<i32> for Vec2 {
    type Output = Vec2;

    fn mul(self, k: i32) -> Vec2 {
        Vec2 {
            x: k * self.x,
            y: k * self.y

        }
    }
}

impl Mul<Vec2> for i32 {
    type Output = Vec2;

    fn mul(self, v: Vec2) -> Vec2 {
        Vec2 {
            x: self * v.x,
            y: self * v.y

        }
    }
}

impl AddAssign for Vec2 {
    /// `a += b`. Chú ý là `&mut self`: sửa tại chỗ, không trả về gì.
    fn add_assign(&mut self, other: Vec2) {
        self.x += other.x;
        self.y += other.y;
    }
}

/// Bài 7 (tiếp): Tổng tất cả vector, slice rỗng thì `(0, 0)`.
/// Dùng `Vec2::default()` và `+=` vừa viết.
pub fn sum_vectors(vs: &[Vec2]) -> Vec2 {
    let mut res = Vec2::new(0, 0);

    for i in vs {
        res.add_assign(*i);
    }

    res
}

/// Phiên bản phần mềm, dạng `major.minor.patch`.
///
/// `derive(PartialOrd, Ord)` so sánh theo thứ tự khai báo field: major, rồi minor, rồi patch.
/// Nhờ vậy 1.10.0 > 1.9.3, điều mà so sánh chuỗi "1.10.0" < "1.9.3" làm sai.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version {
    pub major: u32,
    pub minor: u32,
    pub patch: u32,
}

#[derive(Debug, PartialEq)]
pub enum VersionError {
    /// Không đúng 3 phần khi tách theo dấu '.', chứa số phần đếm được.
    PartCount(usize),
    /// Một phần không phải số `u32`. Giữ lỗi gốc của std.
    Number(ParseIntError),
}

// Có sẵn (đã học ở bài 05): để `?` tự đổi ParseIntError thành VersionError.
impl From<ParseIntError> for VersionError {
    fn from(e: ParseIntError) -> Self {
        VersionError::Number(e)
    }
}

/// Bài 8: implement `FromStr` để viết được `"1.2.3".parse::<Version>()`.
///
/// - Bỏ khoảng trắng hai đầu, rồi bỏ MỘT chữ `v` thường ở đầu nếu có ("v1.2.3" hợp lệ,
///   "V1.2.3" thì không: chữ `V` hoa thành một phần của số đầu tiên và parse lỗi).
/// - Tách theo '.', phải ĐÚNG 3 phần, ngược lại `PartCount(số phần)`.
///   Chú ý: "" tách ra được 1 phần (chuỗi rỗng), "1.2.3." tách ra 4 phần (phần cuối rỗng).
/// - Đúng 3 phần rồi thì mới parse từng phần thành `u32` (không trim từng phần).
///   Phần nào lỗi thì `Number(lỗi gốc)`, phần bên trái được kiểm tra trước.
impl FromStr for Version {
    type Err = VersionError;

    fn from_str(s: &str) -> Result<Version, VersionError> {
        let s = s.trim();
        let s = s.strip_prefix('v').unwrap_or(s);

        let parts: Vec<&str> = s.split('.').collect();
        if parts.len() != 3 {
            return Err(VersionError::PartCount(parts.len()));
        }

        Ok(Version {
            major: parts[0].parse()?,
            minor: parts[1].parse()?,
            patch: parts[2].parse()?,
        })
    }
}

/// Bài 8 (tiếp): in dạng `1.2.3` (không có chữ v). "v01.02.3" parse ra rồi in lại thành "1.2.3".
impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Player {
    pub name: String,
    pub score: u32,
}

/// Bài 9: thứ tự xếp hạng. Người "nhỏ hơn" là người đứng TRƯỚC trên bảng xếp hạng:
///
/// - điểm CAO hơn đứng trước,
/// - cùng điểm thì tên đứng trước theo thứ tự so sánh chuỗi thông thường (`"an" < "bình"`).
///
/// Nhờ vậy `players.sort()` xếp ngay ra bảng xếp hạng, không cần closure.
impl Ord for Player {
    fn cmp(&self, other: &Self) -> Ordering {
        self.score
            .cmp(&other.score)
            .reverse()
            .then(self.name.cmp(&other.name))
    }
}

// Có sẵn, không cần sửa: PartialOrd luôn phải nhất quán với Ord.
impl PartialOrd for Player {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// Bài 9 (tiếp): Tên của `n` người đứng đầu bảng xếp hạng, theo thứ tự hạng.
/// Ít hơn `n` người thì trả về hết. Hàm nhận `Vec<Player>` (lấy ownership), nên được phép sắp
/// xếp tại chỗ, và được MOVE tên ra mà không cần clone.
pub fn top_names(mut players: Vec<Player>, n: usize) -> Vec<String> {
    players.sort();
    players.truncate(n);

    let mut res = Vec::new();
    for p in players {
        res.push(p.name);
    }

    res
}

// ═════════════════════════════════════════════════════════════════════════════
// Phần E: trait object
// ═════════════════════════════════════════════════════════════════════════════

/// Bài 10: Tổng diện tích một danh sách hình THUỘC NHIỀU KIỂU KHÁC NHAU.
/// `&dyn Shape`: tham chiếu tới một giá trị kiểu nào đó có implement Shape (phần 10 của main.rs).
/// Danh sách rỗng: 0.0.
pub fn total_area(shapes: &[&dyn Shape]) -> f64 {
    let mut sum = 0f64;
    for i in shapes {
        sum += i.area();
    }

    sum
}

/// Bài 10 (tiếp): Hình có diện tích lớn nhất. Bằng nhau thì hình ĐẦU TIÊN thắng. Rỗng: `None`.
///
/// Lifetime `'a` nói: hình trả về chính là một phần tử trong danh sách, nên nó sống được bằng
/// các hình gốc, không phụ thuộc vào slice `shapes` (slice có thể chỉ là mảng tạm).
pub fn largest_shape<'a>(shapes: &[&'a dyn Shape]) -> Option<&'a dyn Shape> {
    let mut max_shape = *shapes.first()?;   // rỗng thì return None luôn
    for &s in shapes {
        if s.area() > max_shape.area() {
            max_shape = s;
        }
    }
    Some(max_shape)
}

// ═════════════════════════════════════════════════════════════════════════════
// Phần F: lifetime
// ═════════════════════════════════════════════════════════════════════════════

/// Bài 11: Dòng dài nhất trong `text`, sau khi bỏ khoảng trắng hai đầu dòng. Trả về slice đã trim.
///
/// - Độ dài tính theo SỐ KÝ TỰ (`chars().count()`), không phải số byte: "đường" dài 5 ký tự
///   nhưng 9 byte, nên ngắn hơn "abcdef".
/// - Dòng rỗng (sau khi trim) bị bỏ qua. Cùng độ dài thì dòng xuất hiện trước thắng.
/// - Không có dòng nào khác rỗng: trả về `fallback`.
///
/// Kết quả có thể là một phần của `text` hoặc chính `fallback`, nên cả hai cùng mang `'a`
/// (giống `longest` ở phần 12 của main.rs).
pub fn longest_line<'a>(text: &'a str, fallback: &'a str) -> &'a str {
    let mut max_count = 0;
    let mut line= fallback;


    for l in text.split('\n') {
        let l = l.trim();
        let count = l.chars().count();

        if count > max_count {
            max_count = count;
            line = l;

        }
    }

    line
}

/// Bộ tách từ: đọc lần lượt từng từ (phân cách bằng khoảng trắng bất kỳ) mà không copy chuỗi.
/// Mỗi từ trả về là một slice của văn bản gốc.
pub struct Words<'a> {
    text: &'a str,
    /// Vị trí (theo BYTE) mà lần đọc tiếp theo bắt đầu tìm.
    pos: usize,
}

impl<'a> Words<'a> {
    pub fn new(text: &'a str) -> Self {
        Words { text, pos: 0 }
    }

    /// Bài 12: Từ tiếp theo, hoặc `None` khi đã hết (gọi tiếp sau đó vẫn là `None`).
    ///
    /// Chú ý kiểu trả về là `&'a str`, KHÔNG phải `&str`. Theo luật elision 3, `&str` sẽ mượn từ
    /// `&mut self`, tức là giữ một từ trong tay thì không gọi `next_word` tiếp được nữa. Với `'a`,
    /// từ mượn thẳng từ văn bản gốc, nên vừa giữ nhiều từ vừa đọc tiếp được (test kiểm tra điều đó).
    ///
    /// Gợi ý:
    /// - `let rest = &self.text[self.pos..];` là phần chưa đọc. `rest.trim_start()` bỏ khoảng
    ///   trắng đầu, và hiệu `rest.len() - trimmed.len()` cho biết đã bỏ bao nhiêu byte.
    /// - `trimmed.find(char::is_whitespace)` trả về vị trí byte của khoảng trắng đầu tiên, hoặc
    ///   `None` nếu từ này kéo dài tới hết chuỗi.
    /// - Nhớ cập nhật `self.pos`. Mọi vị trí ở đây đều là byte, và đều nằm đúng ranh giới ký tự
    ///   (vì `trim_start` và `find` không cắt giữa ký tự), nên cắt slice không panic.
    pub fn next_word(&mut self) -> Option<&'a str> {
        let rest = &self.text[self.pos..];
        let trimmed = rest.trim_start();
        if trimmed.is_empty() {
            self.pos = self.text.len();
            return None;
        }

        let skipped = rest.len() - trimmed.len();
        let len = trimmed.find(char::is_whitespace).unwrap_or(trimmed.len());
        self.pos += skipped + len;

        Some(&trimmed[..len])
    }

    /// Bài 12 (tiếp): Phần văn bản chưa đọc, đã bỏ khoảng trắng ở ĐẦU (giữ khoảng trắng cuối).
    /// Đọc hết thì "".
    pub fn rest(&self) -> &'a str {
        self.text[self.pos..].trim_start()
    }
}

// ═════════════════════════════════════════════════════════════════════════════
// Test
// ═════════════════════════════════════════════════════════════════════════════

#[cfg(test)]
mod tests {
    use super::*;

    /// So sánh số thực có sai số. `==` trên f64 dễ sai vì làm tròn.
    fn assert_close(actual: f64, expected: f64) {
        assert!((actual - expected).abs() < 1e-9, "{actual} khác {expected}");
    }

    fn player(name: &str, score: u32) -> Player {
        Player {
            name: name.to_string(),
            score,
        }
    }

    fn version(major: u32, minor: u32, patch: u32) -> Version {
        Version {
            major,
            minor,
            patch,
        }
    }

    fn int_err(s: &str) -> ParseIntError {
        s.parse::<u32>().unwrap_err()
    }

    // ── Phần A ───────────────────────────────────────────────────────────────

    #[test]
    fn test_shape_circle() {
        let c = Circle { radius: 1.0 };
        assert_eq!(c.name(), "hình tròn");
        assert_close(c.area(), PI);
        assert_close(c.perimeter(), 2.0 * PI);

        let c = Circle { radius: 2.5 };
        assert_close(c.area(), 19.634954084936208);
        assert_close(c.perimeter(), 15.707963267948966);
    }

    #[test]
    fn test_shape_rectangle() {
        let r = Rectangle {
            width: 2.0,
            height: 3.0,
        };
        assert_eq!(r.name(), "hình chữ nhật");
        assert_close(r.area(), 6.0);
        assert_close(r.perimeter(), 10.0);

        let sq = Rectangle {
            width: 4.0,
            height: 4.0,
        };
        assert_eq!(sq.name(), "hình vuông");
        assert_close(sq.area(), 16.0);
        assert_close(sq.perimeter(), 16.0);
    }

    #[test]
    fn test_shape_triangle() {
        let t = Triangle {
            a: 3.0,
            b: 4.0,
            c: 5.0,
        };
        assert_eq!(t.name(), "tam giác");
        assert_close(t.area(), 6.0);
        assert_close(t.perimeter(), 12.0);

        let t = Triangle {
            a: 5.0,
            b: 5.0,
            c: 5.0,
        };
        assert_eq!(t.name(), "tam giác đều");
        assert_close(t.area(), 10.825317547305483);

        // Cặp cạnh bằng nhau ở vị trí nào cũng là tam giác cân.
        for (a, b, c) in [(2.0, 2.0, 3.0), (2.0, 3.0, 2.0), (3.0, 2.0, 2.0)] {
            assert_eq!(Triangle { a, b, c }.name(), "tam giác cân");
        }
    }

    #[test]
    fn test_describe() {
        assert_eq!(
            Circle { radius: 1.0 }.describe(),
            "hình tròn: diện tích 3.14, chu vi 6.28"
        );
        assert_eq!(
            Circle { radius: 0.5 }.describe(),
            "hình tròn: diện tích 0.79, chu vi 3.14"
        );
        assert_eq!(
            Rectangle {
                width: 2.0,
                height: 3.0
            }
            .describe(),
            "hình chữ nhật: diện tích 6.00, chu vi 10.00"
        );
        assert_eq!(
            Triangle {
                a: 3.0,
                b: 4.0,
                c: 5.0
            }
            .describe(),
            "tam giác: diện tích 6.00, chu vi 12.00"
        );
    }

    // ── Phần B ───────────────────────────────────────────────────────────────

    #[test]
    fn test_largest() {
        assert_eq!(largest(&[3, 7, 2]), Some(&7));
        assert_eq!(largest(&[-5]), Some(&-5));
        assert_eq!(largest::<i32>(&[]), None);
        assert_eq!(largest(&[1.5, -2.0, 9.25, 0.0]), Some(&9.25));
        // char so sánh theo mã Unicode: 'ă' là U+0103, lớn hơn 'z' (U+007A).
        assert_eq!(largest(&['a', 'z', 'ă']), Some(&'ă'));

        // String không Copy, vẫn chạy được vì hàm chỉ trả về tham chiếu.
        let fruits = vec![
            String::from("táo"),
            String::from("xoài"),
            String::from("chuối"),
        ];
        assert_eq!(largest(&fruits), Some(&String::from("xoài")));

        // Bằng nhau thì phần tử đầu tiên thắng: kiểm tra bằng ĐỊA CHỈ, vì v[1] và v[3] cùng giá trị.
        let v = [3, 7, 2, 7];
        assert!(std::ptr::eq(largest(&v).unwrap(), &v[1]));
    }

    #[test]
    fn test_compress() {
        assert_eq!(compress(&[1, 1, 2, 2, 2, 1, 3, 3]), vec![1, 2, 1, 3]);
        assert_eq!(compress(&[5]), vec![5]);
        assert_eq!(compress::<i32>(&[]), Vec::<i32>::new());
        assert_eq!(compress(&[1, 2, 3]), vec![1, 2, 3]);

        let chars: Vec<char> = "aaabccddddă".chars().collect();
        assert_eq!(compress(&chars), vec!['a', 'b', 'c', 'd', 'ă']);

        let words = [
            String::from("ok"),
            String::from("ok"),
            String::from("lỗi"),
            String::from("ok"),
        ];
        assert_eq!(
            compress(&words),
            vec![String::from("ok"), String::from("lỗi"), String::from("ok")]
        );
    }

    // ── Phần C ───────────────────────────────────────────────────────────────

    #[test]
    fn test_stack_basic() {
        let mut s: Stack<i32> = Stack::new();
        assert!(s.is_empty());
        assert_eq!(s.len(), 0);
        assert_eq!(s.peek(), None);

        s.push(1);
        s.push(2);
        s.push(3);
        assert!(!s.is_empty());
        assert_eq!(s.len(), 3);
        assert_eq!(s.peek(), Some(&3));
        assert_eq!(s.len(), 3); // peek không lấy ra

        assert_eq!(s.pop(), Some(3));
        assert_eq!(s.pop(), Some(2));
        assert_eq!(s.len(), 1);
        assert_eq!(s.pop(), Some(1));
        assert_eq!(s.pop(), None);
        assert!(s.is_empty());

        // Stack của kiểu không Copy: pop chuyển ownership ra ngoài.
        let mut names: Stack<String> = Stack::default();
        names.push(String::from("an"));
        let taken: String = names.pop().unwrap();
        assert_eq!(taken, "an");
    }

    #[test]
    fn test_stack_max() {
        let mut s: Stack<i32> = Stack::new();
        assert_eq!(s.max(), None);
        s.push(3);
        s.push(9);
        s.push(2);
        assert_eq!(s.max(), Some(&9));
        assert_eq!(s.peek(), Some(&2)); // max không làm đổi stack

        let mut shapes: Stack<Rectangle> = Stack::new();
        shapes.push(Rectangle {
            width: 1.0,
            height: 1.0,
        });
        assert_eq!(shapes.len(), 1);
        // shapes.max();   // ❌ không biên dịch: Rectangle không có PartialOrd
    }

    #[test]
    fn test_stack_display() {
        let mut s: Stack<i32> = Stack::new();
        assert_eq!(s.to_string(), "[]");
        s.push(1);
        assert_eq!(s.to_string(), "[1]");
        s.push(2);
        s.push(3);
        assert_eq!(s.to_string(), "[1, 2, 3]");
        assert_eq!(format!("{s}"), "[1, 2, 3]");

        let mut words = Stack::new();
        words.push(String::from("a"));
        words.push(String::from("b"));
        assert_eq!(words.to_string(), "[a, b]"); // Display: không có dấu nháy

        let mut fs = Stack::new();
        fs.push(1.5);
        fs.push(2.0);
        assert_eq!(fs.to_string(), "[1.5, 2]"); // Display của f64 in 2.0 thành "2"
    }

    // ── Phần D ───────────────────────────────────────────────────────────────

    #[test]
    fn test_vec2_ops() {
        let a = Vec2::new(1, 2);
        let b = Vec2::new(3, -4);
        assert_eq!(a + b, Vec2::new(4, -2));
        assert_eq!(a - b, Vec2::new(-2, 6));
        assert_eq!(-a, Vec2::new(-1, -2));
        assert_eq!(a * 3, Vec2::new(3, 6));
        assert_eq!(3 * a, Vec2::new(3, 6));
        assert_eq!(-2 * b, Vec2::new(-6, 8));
        assert_eq!(a + b * 2 - a, Vec2::new(6, -8)); // ưu tiên toán tử như bình thường

        let mut c = a;
        c += b;
        c += b;
        assert_eq!(c, Vec2::new(7, -6));
        assert_eq!(a, Vec2::new(1, 2)); // a không đổi: c là bản sao (Copy)
    }

    #[test]
    fn test_sum_vectors() {
        assert_eq!(sum_vectors(&[]), Vec2::new(0, 0));
        assert_eq!(sum_vectors(&[Vec2::new(5, -1)]), Vec2::new(5, -1));
        assert_eq!(
            sum_vectors(&[Vec2::new(1, 2), Vec2::new(3, 4), Vec2::new(-10, 0)]),
            Vec2::new(-6, 6)
        );
    }

    #[test]
    fn test_version_parse_ok() {
        assert_eq!("1.2.3".parse::<Version>(), Ok(version(1, 2, 3)));
        assert_eq!("v1.2.3".parse(), Ok(version(1, 2, 3)));
        assert_eq!("  v0.10.0 \n".parse(), Ok(version(0, 10, 0)));
        assert_eq!("2026.12.4".parse(), Ok(version(2026, 12, 4)));
        assert_eq!(Version::from_str("01.002.3"), Ok(version(1, 2, 3)));
    }

    #[test]
    fn test_version_parse_errors() {
        assert_eq!("1.2".parse::<Version>(), Err(VersionError::PartCount(2)));
        assert_eq!(
            "1.2.3.4".parse::<Version>(),
            Err(VersionError::PartCount(4))
        );
        assert_eq!("1.2.3.".parse::<Version>(), Err(VersionError::PartCount(4)));
        assert_eq!("".parse::<Version>(), Err(VersionError::PartCount(1)));
        assert_eq!("v".parse::<Version>(), Err(VersionError::PartCount(1)));
        assert_eq!(
            "1.x.3".parse::<Version>(),
            Err(VersionError::Number(int_err("x")))
        );
        assert_eq!(
            "1..3".parse::<Version>(),
            Err(VersionError::Number(int_err("")))
        );
        assert_eq!(
            "1. 2.3".parse::<Version>(),
            Err(VersionError::Number(int_err(" 2")))
        );
        assert_eq!(
            "V1.2.3".parse::<Version>(),
            Err(VersionError::Number(int_err("V1")))
        );
        assert_eq!(
            "vv1.2.3".parse::<Version>(),
            Err(VersionError::Number(int_err("v1")))
        );
        assert_eq!(
            "-1.2.3".parse::<Version>(),
            Err(VersionError::Number(int_err("-1")))
        );
        // Phần bên trái được kiểm tra trước.
        assert_eq!(
            "a.b.c".parse::<Version>(),
            Err(VersionError::Number(int_err("a")))
        );
    }

    #[test]
    fn test_version_display_and_order() {
        assert_eq!(version(1, 2, 3).to_string(), "1.2.3");
        let v: Version = "v01.002.3".parse().unwrap();
        assert_eq!(v.to_string(), "1.2.3");

        // Phần này chạy nhờ derive, không cần bạn viết gì: chỉ để thấy derive(Ord) làm đúng việc.
        let old: Version = "1.9.3".parse().unwrap();
        let new: Version = "1.10.0".parse().unwrap();
        assert!(new > old);
        assert!("1.10.0" < "1.9.3"); // còn so sánh chuỗi thì sai
        let mut vs = vec![new, version(0, 1, 0), old];
        vs.sort();
        assert_eq!(vs, vec![version(0, 1, 0), old, new]);
    }

    #[test]
    fn test_player_ord() {
        // Điểm cao hơn đứng trước, tức là "nhỏ hơn".
        assert_eq!(player("an", 95).cmp(&player("bình", 90)), Ordering::Less);
        assert_eq!(player("an", 90).cmp(&player("bình", 95)), Ordering::Greater);
        // Cùng điểm: theo tên.
        assert_eq!(player("an", 90).cmp(&player("bình", 90)), Ordering::Less);
        assert_eq!(
            player("chi", 90).cmp(&player("bình", 90)),
            Ordering::Greater
        );
        assert_eq!(player("an", 90).cmp(&player("an", 90)), Ordering::Equal);
        assert!(player("an", 100) < player("an", 99));

        let mut ps = sample_players();
        ps.sort();
        assert_eq!(
            ps,
            vec![
                player("bình", 95),
                player("an", 90),
                player("chi", 90),
                player("dũng", 70)
            ]
        );
    }

    fn sample_players() -> Vec<Player> {
        vec![
            player("dũng", 70),
            player("chi", 90),
            player("bình", 95),
            player("an", 90),
        ]
    }

    #[test]
    fn test_top_names() {
        assert_eq!(top_names(sample_players(), 3), vec!["bình", "an", "chi"]);
        assert_eq!(top_names(sample_players(), 1), vec!["bình"]);
        assert_eq!(
            top_names(sample_players(), 10),
            vec!["bình", "an", "chi", "dũng"]
        );
        assert_eq!(top_names(sample_players(), 0), Vec::<String>::new());
        assert_eq!(top_names(Vec::new(), 3), Vec::<String>::new());
    }

    // ── Phần E ───────────────────────────────────────────────────────────────

    #[test]
    fn test_total_area() {
        let c = Circle { radius: 1.0 };
        let r = Rectangle {
            width: 2.0,
            height: 3.0,
        };
        let t = Triangle {
            a: 3.0,
            b: 4.0,
            c: 5.0,
        };
        // Ba kiểu khác nhau trong cùng một mảng: chỉ làm được với trait object.
        assert_close(total_area(&[&c, &r, &t]), PI + 12.0);
        assert_close(total_area(&[&r, &r]), 12.0);
        assert_close(total_area(&[]), 0.0);
    }

    #[test]
    fn test_largest_shape() {
        let small = Circle { radius: 1.0 }; // 3.14
        let rect = Rectangle {
            width: 2.0,
            height: 3.0,
        }; // 6
        let tri = Triangle {
            a: 3.0,
            b: 4.0,
            c: 5.0,
        }; // 6
        let big = Circle { radius: 2.0 }; // 12.57

        assert_eq!(
            largest_shape(&[&small, &big, &rect]).unwrap().name(),
            "hình tròn"
        );
        assert_close(
            largest_shape(&[&small, &big, &rect]).unwrap().area(),
            4.0 * PI,
        );
        // Bằng nhau thì hình đầu tiên thắng.
        assert_eq!(
            largest_shape(&[&rect, &tri]).unwrap().name(),
            "hình chữ nhật"
        );
        assert_eq!(
            largest_shape(&[&small, &tri, &rect]).unwrap().name(),
            "tam giác"
        );
        assert!(largest_shape(&[]).is_none());

        // Nhờ `'a`, kết quả sống lâu hơn mảng tạm `[&small, &rect]` đã tạo ra nó.
        let winner;
        {
            let list = [&small as &dyn Shape, &rect];
            winner = largest_shape(&list);
        }
        assert_eq!(winner.unwrap().name(), "hình chữ nhật");
    }

    // ── Phần F ───────────────────────────────────────────────────────────────

    #[test]
    fn test_longest_line() {
        assert_eq!(longest_line("ngắn\ndài hơn chút\nvừa", "-"), "dài hơn chút");
        // Đếm ký tự, không đếm byte: "đường" 5 ký tự (9 byte), "abcdef" 6 ký tự.
        assert_eq!(longest_line("đường\nabcdef", "-"), "abcdef");
        // Kết quả đã trim.
        assert_eq!(longest_line("  một hai  \nba", "-"), "một hai");
        // Bằng nhau thì dòng đầu thắng.
        assert_eq!(longest_line("abc\nxyz", "-"), "abc");
        // Không có dòng nào có chữ.
        assert_eq!(longest_line("", "(trống)"), "(trống)");
        assert_eq!(longest_line("\n   \n\t\n", "(trống)"), "(trống)");
        // Khoảng trắng hai đầu không được tính vào độ dài.
        assert_eq!(longest_line("          a\nbc", "-"), "bc");
    }

    #[test]
    fn test_longest_line_lifetime() {
        let text = String::from("dòng một\ndòng thứ hai");
        let fallback = String::from("không có gì");
        let result = longest_line(&text, &fallback);
        // Kết quả là một slice NẰM TRONG `text` (không phải bản sao).
        assert_eq!(result, "dòng thứ hai");
        assert!(text.contains(result));
        let second_line = text.lines().nth(1).unwrap();
        assert!(std::ptr::eq(result.as_ptr(), second_line.as_ptr()));
    }

    #[test]
    fn test_words_basic() {
        let mut w = Words::new("  xin   chào\tthế  giới\n");
        assert_eq!(w.rest(), "xin   chào\tthế  giới\n");
        assert_eq!(w.next_word(), Some("xin"));
        assert_eq!(w.rest(), "chào\tthế  giới\n");
        assert_eq!(w.next_word(), Some("chào"));
        assert_eq!(w.next_word(), Some("thế"));
        assert_eq!(w.rest(), "giới\n");
        assert_eq!(w.next_word(), Some("giới"));
        assert_eq!(w.rest(), "");
        assert_eq!(w.next_word(), None);
        assert_eq!(w.next_word(), None); // gọi tiếp vẫn None

        let mut empty = Words::new("");
        assert_eq!(empty.rest(), "");
        assert_eq!(empty.next_word(), None);

        let mut blank = Words::new(" \t\n ");
        assert_eq!(blank.next_word(), None);
        assert_eq!(blank.rest(), "");

        let mut one = Words::new("rust");
        assert_eq!(one.next_word(), Some("rust"));
        assert_eq!(one.next_word(), None);
    }

    #[test]
    fn test_words_lifetime() {
        let text = String::from("một hai ba bốn");

        // Giữ nhiều từ trong Vec trong khi vẫn gọi next_word tiếp: chỉ được vì kiểu trả về là
        // `&'a str` (mượn `text`). Nếu là `&str` mượn từ `&mut self`, đoạn này không biên dịch.
        let mut w = Words::new(&text);
        let mut words = Vec::new();
        while let Some(word) = w.next_word() {
            words.push(word);
        }
        assert_eq!(words, vec!["một", "hai", "ba", "bốn"]);

        // Từ đọc ra vẫn dùng được sau khi bộ tách từ đã bị huỷ.
        let first;
        let leftover;
        {
            let mut w2 = Words::new(&text);
            first = w2.next_word().unwrap();
            leftover = w2.rest();
        }
        assert_eq!(first, "một");
        assert_eq!(leftover, "hai ba bốn");
        // Và đó là slice của chính `text`, không phải bản sao.
        assert!(std::ptr::eq(first.as_ptr(), text.as_ptr()));
    }
}
