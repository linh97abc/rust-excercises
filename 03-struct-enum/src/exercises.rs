//! Bài tập bài 03. Thay mỗi `todo!()` bằng code của bạn, rồi chạy:
//!
//!     cargo test -p struct-enum              # chạy tất cả
//!     cargo test -p struct-enum parse_age    # chỉ chạy test có tên chứa "parse_age"
//!
//! Ràng buộc: chỉ dùng kiến thức của bài 01 đến 03. Chưa dùng Vec, toán tử `?` (bài 05),
//! và các method nhận closure như `.map()`, `.and_then()`, `.unwrap_or_else()` (bài 07).
//! Hãy tự viết `match` / `if let` / `let ... else`: đó chính là nội dung của bài này.
//! Được dùng: `.trim()`, `.is_empty()`, `.parse::<T>()`, `.split_once(' ')`,
//! `.checked_add()` / `.checked_sub()` / `.checked_mul()`, `String::from`, `format!`.
//! KHÔNG dùng `.checked_div()` ở bài 7 (đó chính là đề bài).
//!
//! Đề bài đã cố định các kiểu dữ liệu và chữ ký hàm. Bạn chỉ viết phần thân.

// Tắt cảnh báo "chưa dùng" khi bài còn là todo!(). Làm xong thì có thể xoá dòng này.
#![allow(unused_variables, dead_code)]

// ═════════════════════════════════════════════════════════════════════════════
// Phần A: struct và impl
// ═════════════════════════════════════════════════════════════════════════════

use crate::exercises::BankError::ZeroAmount;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rectangle {
    pub width: u32,
    pub height: u32,
}

impl Rectangle {
    /// Bài 1a: Tạo hình chữ nhật mới. Dùng field init shorthand.
    pub fn new(width: u32, height: u32) -> Self {
        Rectangle { width, height }
    }

    /// Bài 1b: Diện tích.
    pub fn area(&self) -> u32 {
        self.width * self.height
    }

    /// Bài 1c: Có phải hình vuông không?
    pub fn is_square(&self) -> bool {
        self.width == self.height
    }

    /// Bài 2: `other` có đặt vừa bên trong `self` không? Bằng kích thước cũng tính là vừa.
    /// Được phép xoay `other` 90 độ (đổi chỗ width và height).
    /// Ví dụ 10x5 chứa được 5x10? Có (xoay lại thành 10x5). Chứa được 6x6? Không.
    pub fn can_hold(&self, other: &Rectangle) -> bool {
        if (self.height >= other.height) && (self.width >= other.width) {
            return true;
        }

        if (self.height >= other.width) && (self.width >= other.height) {
            return true;
        }

        false
    }

    /// Bài 3a: Associated function tạo hình vuông cạnh `size`.
    pub fn square(size: u32) -> Self {
        Rectangle {
            width: size,
            height: size,
        }
    }

    /// Bài 3b: Phóng to tại chỗ: nhân cả hai cạnh với `factor`.
    pub fn scale(&mut self, factor: u32) {
        self.height *= factor;
        self.width *= factor;
    }
}

// ═════════════════════════════════════════════════════════════════════════════
// Phần B: enum và match
// ═════════════════════════════════════════════════════════════════════════════

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Direction {
    North,
    East,
    South,
    West,
}

impl Direction {
    /// Bài 4a: Quay phải 90 độ: North -> East -> South -> West -> North.
    /// Chú ý: method nhận `self` (không phải `&self`), được vì Direction là Copy.
    pub fn turn_right(self) -> Self {
        match self {
            Direction::North => Direction::East,
            Direction::East => Direction::South,
            Direction::South => Direction::West,
            Direction::West => Direction::North,
        }
    }

    /// Bài 4b: Hướng ngược lại. Thử viết bằng `turn_right` thay vì match lần nữa.
    pub fn opposite(self) -> Self {
        self.turn_right().turn_right()
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Shape {
    Circle { radius: f64 },
    Rect { w: f64, h: f64 },
    Triangle { base: f64, height: f64 },
}

impl Shape {
    /// Bài 5: Diện tích của hình. Hằng số pi là `std::f64::consts::PI`.
    pub fn area(&self) -> f64 {
        match self {
            Self::Circle { radius } => std::f64::consts::PI * radius * radius,
            Self::Rect { w, h } => w * h,
            Self::Triangle { base, height } => 0.5 * base * height,
        }
    }
}

/// Bài 6: Đổi điểm số (0 đến 100) thành xếp loại:
///   90..=100 -> 'A', 80..=89 -> 'B', 70..=79 -> 'C', 50..=69 -> 'D', 0..=49 -> 'F'.
/// Điểm lớn hơn 100 là không hợp lệ: trả về None.
/// Dùng range pattern trong match.
pub fn grade(score: u32) -> Option<char> {
    match score {
        90..=100 => Some('A'),
        80..=89 => Some('B'),
        70..=79 => Some('C'),
        50..=69 => Some('D'),
        0..=49 => Some('F'),
        _ => None,
    }
}

// ═════════════════════════════════════════════════════════════════════════════
// Phần C: Option
// ═════════════════════════════════════════════════════════════════════════════

/// Bài 7: Chia nguyên `a / b`, trả về None nếu phép chia không thực hiện được.
/// Có HAI trường hợp làm phép chia i32 bị panic. Một cái thì ai cũng biết, cái còn lại
/// thì xem test. (Gợi ý: phạm vi của i32 là -2147483648 đến 2147483647.)
pub fn safe_divide(a: i32, b: i32) -> Option<i32> {
    if b == 0 {
        return None;
    }

    if a == i32::MIN && b == -1 {
        return None;
    }

    Some(a / b)
}

/// Bài 8: Phần tử lớn nhất của slice, slice rỗng thì None.
pub fn max_of(xs: &[i32]) -> Option<i32> {
    if xs.is_empty() {
        return None;
    }

    let mut max = xs[0];

    for &i in xs {
        if i > max {
            max = i;
        }
    }

    Some(max)
}

/// Bài 9: Cộng hai Option: chỉ khi cả hai đều là Some thì mới có kết quả.
/// Gợi ý: `match (a, b) { ... }`.
pub fn add_options(a: Option<i32>, b: Option<i32>) -> Option<i32> {
    match (a, b) {
        (Some(x), Some(y)) => Some(x + y),
        _ => None,
    }
}

// ═════════════════════════════════════════════════════════════════════════════
// Phần D: Result và kiểu lỗi tự định nghĩa
// ═════════════════════════════════════════════════════════════════════════════

#[derive(Debug, PartialEq)]
pub enum AgeError {
    Empty,      // chuỗi rỗng (hoặc chỉ toàn khoảng trắng)
    NotANumber, // không phải số nguyên không âm
    TooOld,     // lớn hơn 150
}

/// Bài 10: Parse tuổi từ chuỗi. Bỏ khoảng trắng hai đầu trước khi parse.
/// Tuổi hợp lệ là 0 đến 150. Ví dụ " 42 " -> Ok(42), "-1" -> Err(NotANumber).
/// Chú ý thứ tự kiểm tra: "300" là TooOld chứ không phải NotANumber. Kiểu trả về là u8
/// (tối đa 255), vậy nếu parse thẳng ra u8 thì "300" sẽ báo lỗi gì? Parse ra kiểu nào thì hợp?
pub fn parse_age(s: &str) -> Result<u8, AgeError> {
    let s = s.trim();
    if s.is_empty() {
        return Err(AgeError::Empty);
    }

    // Parse ra u32 (rộng hơn u8) để "300" vẫn parse được, rồi mới so với 150.
    let n: u32 = match s.parse() {
        Ok(n) => n,
        Err(_) => return Err(AgeError::NotANumber),
    };

    if n > 150 {
        return Err(AgeError::TooOld);
    }

    Ok(n as u8) // an toàn: n <= 150 nên vừa u8
}

#[derive(Debug, PartialEq)]
pub enum BankError {
    ZeroAmount,
    InsufficientFunds { needed: u64, available: u64 },
}

#[derive(Debug, PartialEq)]
pub struct Account {
    pub owner: String,
    pub balance: u64,
}

impl Account {
    /// Bài 11a: Mở tài khoản mới với số dư 0.
    /// `owner: &str` nhưng field là String: phải tự tạo String mới.
    pub fn open(owner: &str) -> Self {
        Account {
            owner: String::from(owner),
            balance: 0,
        }
    }

    /// Bài 11b: Nạp tiền. Nạp 0 thì trả về Err(ZeroAmount) và không thay đổi gì.
    /// Thành công thì trả về Ok(()), tức là "thành công, không có gì để trả".
    pub fn deposit(&mut self, amount: u64) -> Result<(), BankError> {
        if amount == 0 {
            return Err(ZeroAmount);
        }
        self.balance += amount;
        Ok(())
    }

    /// Bài 11c: Rút tiền, thành công thì trả về số dư MỚI.
    /// Rút 0 thì Err(ZeroAmount). Không đủ tiền thì Err(InsufficientFunds { needed, available })
    /// với needed = số tiền muốn rút, available = số dư hiện tại, và số dư không đổi.
    pub fn withdraw(&mut self, amount: u64) -> Result<u64, BankError> {
        if amount == 0 {
            return Err(ZeroAmount);
        }

        if self.balance < amount {
            return Err(BankError::InsufficientFunds {
                needed: amount,
                available: self.balance,
            });
        }

        self.balance -= amount;
        Ok(self.balance)
    }
}

#[derive(Debug, PartialEq)]
pub enum CalcError {
    BadFormat,         // không đúng dạng "<số> <phép toán> <số>"
    BadNumber,         // một trong hai vế không phải số i32
    UnknownOp(String), // phép toán không phải + - * /, mang theo phép toán đó
    DivByZero,
    Overflow,
}

/// Bài 12 (khó hơn): Tính biểu thức dạng "<số> <phép toán> <số>", các phần cách nhau
/// đúng MỘT dấu cách, ví dụ "12 * -3" -> Ok(-36), "7 / 2" -> Ok(3) (chia nguyên).
/// Bỏ khoảng trắng hai đầu chuỗi trước.
///
/// Gợi ý:
///   - `s.split_once(' ')` trả về `Option<(&str, &str)>`: phần trước và sau dấu cách ĐẦU TIÊN.
///     Gọi hai lần là tách được ba phần.
///   - Tràn số thì trả về Overflow: dùng `checked_add` / `checked_sub` / `checked_mul`
///     (trả về Option), và tái sử dụng `safe_divide` của bài 7 nếu được.
///   - Chia cho 0 là DivByZero, còn i32::MIN / -1 là Overflow.
///   - Viết thêm hàm phụ nếu thấy cần, ví dụ `fn parse_num(s: &str) -> Result<i32, CalcError>`.
pub fn eval(s: &str) -> Result<i32, CalcError> {
    // Tách thành 3 phần: "<a> <op> <b>". split_once trả về Option,
    // nên dùng match để biến None thành Err(BadFormat).
    let (left, rest) = match s.trim().split_once(' ') {
        Some(pair) => pair,
        None => return Err(CalcError::BadFormat),
    };
    let (op, right) = match rest.split_once(' ') {
        Some(pair) => pair,
        None => return Err(CalcError::BadFormat),
    };

    let a = match parse_num(left) {
        Ok(n) => n,
        Err(e) => return Err(e),
    };
    let b = match parse_num(right) {
        Ok(n) => n,
        Err(e) => return Err(e),
    };

    let result = match op {
        "+" => a.checked_add(b),
        "-" => a.checked_sub(b),
        "*" => a.checked_mul(b),
        "/" => {
            if b == 0 {
                return Err(CalcError::DivByZero);
            }
            safe_divide(a, b) // b != 0 rồi, nên None ở đây chỉ có thể là MIN / -1
        }
        other => return Err(CalcError::UnknownOp(other.to_string())),
    };

    // Mọi trường hợp None còn lại đều là tràn số.
    match result {
        Some(n) => Ok(n),
        None => Err(CalcError::Overflow),
    }
}

fn parse_num(s: &str) -> Result<i32, CalcError> {
    match s.parse::<i32>() {
        Ok(n) => Ok(n),
        Err(_) => Err(CalcError::BadNumber),
    }
}

// ─────────────────────────────────────────────────────────────────────────────
#[cfg(test)]
mod tests {
    use super::*;

    // So sánh số thực có sai số. Đừng bao giờ dùng == với f64 (cũng như trong C/C#/Python).
    fn approx_eq(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn test_rectangle_basics() {
        let r = Rectangle::new(3, 4);
        assert_eq!(
            r,
            Rectangle {
                width: 3,
                height: 4
            }
        );
        assert_eq!(r.area(), 12);
        assert!(!r.is_square());
        assert!(Rectangle::new(5, 5).is_square());
        assert_eq!(Rectangle::new(0, 7).area(), 0);
    }

    #[test]
    fn test_rectangle_can_hold() {
        let big = Rectangle::new(10, 5);
        assert!(big.can_hold(&Rectangle::new(3, 2)));
        assert!(big.can_hold(&Rectangle::new(10, 5))); // bằng nhau cũng vừa
        assert!(big.can_hold(&Rectangle::new(5, 10))); // xoay 90 độ
        assert!(big.can_hold(&Rectangle::new(2, 9))); // xoay 90 độ
        assert!(big.can_hold(&Rectangle::new(4, 8))); // xoay thành 8x4 là vừa
        assert!(!big.can_hold(&Rectangle::new(6, 6))); // xoay kiểu nào cũng không vừa
        assert!(!big.can_hold(&Rectangle::new(11, 1)));
        assert!(!Rectangle::new(3, 3).can_hold(&big));
    }

    #[test]
    fn test_rectangle_square_and_scale() {
        let mut s = Rectangle::square(4);
        assert_eq!(s, Rectangle::new(4, 4));
        assert!(s.is_square());

        s.scale(3);
        assert_eq!(s, Rectangle::new(12, 12));

        let mut r = Rectangle::new(2, 5);
        r.scale(0);
        assert_eq!(r.area(), 0);
    }

    #[test]
    fn test_direction() {
        use Direction::*; // để viết North thay vì Direction::North
        assert_eq!(North.turn_right(), East);
        assert_eq!(East.turn_right(), South);
        assert_eq!(South.turn_right(), West);
        assert_eq!(West.turn_right(), North);

        assert_eq!(North.opposite(), South);
        assert_eq!(East.opposite(), West);
        assert_eq!(South.opposite(), North);
        assert_eq!(West.opposite(), East);

        let d = North;
        assert_eq!(d.turn_right().turn_right().turn_right().turn_right(), d);
    }

    #[test]
    fn test_shape_area() {
        let c = Shape::Circle { radius: 2.0 };
        assert!(approx_eq(c.area(), 4.0 * std::f64::consts::PI));
        assert!(approx_eq(Shape::Rect { w: 3.0, h: 2.5 }.area(), 7.5));
        assert!(approx_eq(
            Shape::Triangle {
                base: 4.0,
                height: 3.0
            }
            .area(),
            6.0
        ));
        assert!(approx_eq(Shape::Circle { radius: 0.0 }.area(), 0.0));
    }

    #[test]
    fn test_grade() {
        assert_eq!(grade(100), Some('A'));
        assert_eq!(grade(90), Some('A'));
        assert_eq!(grade(89), Some('B'));
        assert_eq!(grade(80), Some('B'));
        assert_eq!(grade(75), Some('C'));
        assert_eq!(grade(69), Some('D'));
        assert_eq!(grade(50), Some('D'));
        assert_eq!(grade(49), Some('F'));
        assert_eq!(grade(0), Some('F'));
        assert_eq!(grade(101), None);
        assert_eq!(grade(u32::MAX), None);
    }

    #[test]
    fn test_safe_divide() {
        assert_eq!(safe_divide(10, 3), Some(3));
        assert_eq!(safe_divide(-7, 2), Some(-3)); // chia nguyên làm tròn về 0, như C
        assert_eq!(safe_divide(0, 5), Some(0));
        assert_eq!(safe_divide(5, 0), None);
        assert_eq!(safe_divide(i32::MIN, 1), Some(i32::MIN));
        // Bẫy: kết quả đúng là 2147483648, lớn hơn i32::MAX nên tràn số và panic.
        assert_eq!(safe_divide(i32::MIN, -1), None);
    }

    #[test]
    fn test_max_of() {
        assert_eq!(max_of(&[3, 7, 2]), Some(7));
        assert_eq!(max_of(&[-5, -2, -9]), Some(-2)); // bẫy: khởi tạo max = 0 là sai
        assert_eq!(max_of(&[42]), Some(42));
        assert_eq!(max_of(&[]), None);
        assert_eq!(max_of(&[i32::MIN, i32::MIN]), Some(i32::MIN));
    }

    #[test]
    fn test_add_options() {
        assert_eq!(add_options(Some(2), Some(3)), Some(5));
        assert_eq!(add_options(Some(2), None), None);
        assert_eq!(add_options(None, Some(3)), None);
        assert_eq!(add_options(None, None), None);
        assert_eq!(add_options(Some(-1), Some(1)), Some(0));
    }

    #[test]
    fn test_parse_age() {
        assert_eq!(parse_age("42"), Ok(42));
        assert_eq!(parse_age("  7 "), Ok(7));
        assert_eq!(parse_age("0"), Ok(0));
        assert_eq!(parse_age("150"), Ok(150));
        assert_eq!(parse_age(""), Err(AgeError::Empty));
        assert_eq!(parse_age("   "), Err(AgeError::Empty));
        assert_eq!(parse_age("abc"), Err(AgeError::NotANumber));
        assert_eq!(parse_age("4 2"), Err(AgeError::NotANumber));
        assert_eq!(parse_age("-1"), Err(AgeError::NotANumber));
        assert_eq!(parse_age("12.5"), Err(AgeError::NotANumber));
        assert_eq!(parse_age("151"), Err(AgeError::TooOld));
        assert_eq!(parse_age("300"), Err(AgeError::TooOld)); // không vừa u8, nhưng vẫn là TooOld
    }

    #[test]
    fn test_account() {
        let mut acc = Account::open("An");
        assert_eq!(acc.owner, "An");
        assert_eq!(acc.balance, 0);

        assert_eq!(acc.deposit(100), Ok(()));
        assert_eq!(acc.balance, 100);
        assert_eq!(acc.deposit(0), Err(BankError::ZeroAmount));
        assert_eq!(acc.balance, 100);

        assert_eq!(acc.withdraw(30), Ok(70));
        assert_eq!(acc.withdraw(0), Err(BankError::ZeroAmount));
        assert_eq!(
            acc.withdraw(71),
            Err(BankError::InsufficientFunds {
                needed: 71,
                available: 70
            })
        );
        assert_eq!(acc.balance, 70); // rút thất bại thì số dư không đổi
        assert_eq!(acc.withdraw(70), Ok(0));
        assert_eq!(
            acc,
            Account {
                owner: String::from("An"),
                balance: 0
            }
        );
    }

    #[test]
    fn test_eval_ok() {
        assert_eq!(eval("1 + 2"), Ok(3));
        assert_eq!(eval("10 - 25"), Ok(-15));
        assert_eq!(eval("12 * -3"), Ok(-36));
        assert_eq!(eval("7 / 2"), Ok(3));
        assert_eq!(eval("  -8 / 4  "), Ok(-2)); // khoảng trắng hai đầu được bỏ qua
    }

    #[test]
    fn test_eval_errors() {
        assert_eq!(eval(""), Err(CalcError::BadFormat));
        assert_eq!(eval("42"), Err(CalcError::BadFormat));
        assert_eq!(eval("1 +"), Err(CalcError::BadFormat));
        assert_eq!(eval("1+2"), Err(CalcError::BadFormat));
        assert_eq!(eval("a + 2"), Err(CalcError::BadNumber));
        assert_eq!(eval("1 + b"), Err(CalcError::BadNumber));
        assert_eq!(eval("1 + 2 + 3"), Err(CalcError::BadNumber)); // vế phải là "2 + 3"
        assert_eq!(eval("2 % 3"), Err(CalcError::UnknownOp(String::from("%"))));
        assert_eq!(
            eval("2 ** 3"),
            Err(CalcError::UnknownOp(String::from("**")))
        );
        assert_eq!(eval("5 / 0"), Err(CalcError::DivByZero));
        assert_eq!(eval("2147483647 + 1"), Err(CalcError::Overflow));
        assert_eq!(eval("-2147483648 - 1"), Err(CalcError::Overflow));
        assert_eq!(eval("65536 * 65536"), Err(CalcError::Overflow));
        assert_eq!(eval("-2147483648 / -1"), Err(CalcError::Overflow));
    }
}
