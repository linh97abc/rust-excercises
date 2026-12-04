//! Bài tập bài 05. Thay mỗi `todo!()` bằng code của bạn, rồi chạy:
//!
//!     cargo test -p error-handling                # chạy tất cả
//!     cargo test -p error-handling parse_port     # chỉ chạy test có tên chứa "parse_port"
//!
//! Ràng buộc: chỉ dùng kiến thức của bài 01 đến 05. Chưa dùng closure (`|x| ...`) và các
//! method nhận closure như `.map()`, `.map_err(|e| ...)`, `.and_then()`, `.unwrap_or_else()`,
//! `.collect()` (bài 07). Hãy dùng `?`, `match`, `if let`, `let ... else`, `.ok_or(...)`.
//!
//! Được dùng:
//!
//! ```text
//! Result/Option: ?, ok_or, ok, is_ok, is_err, unwrap_or, unwrap_err (chỉ trong test)
//! str:           trim, parse::<T>, lines, enumerate, split(','), split_once, split_whitespace,
//!                nth(n), starts_with, to_string, String::from, format!
//! Khác:          Vec (new, push, pop, len), checked_add/sub/mul/div, write!, u32::from(u16)
//! ```
//!
//! Đề bài đã cố định các kiểu dữ liệu và chữ ký hàm. Bạn chỉ viết phần thân.

// Tắt cảnh báo "chưa dùng" khi bài còn là todo!(). Làm xong thì có thể xoá dòng này.
#![allow(unused_variables, dead_code)]

use std::collections::HashMap;
use std::error::Error;
use std::fmt;
use std::num::ParseIntError;
use std::str::ParseBoolError;

// ═════════════════════════════════════════════════════════════════════════════
// Phần A: toán tử `?`
// ═════════════════════════════════════════════════════════════════════════════

/// Bài 1: Cộng hai số nguyên viết dưới dạng chuỗi. Bỏ khoảng trắng hai đầu trước khi parse.
/// Ví dụ ("12", " 30 ") -> Ok(42).
/// Chuỗi nào không phải số thì trả về đúng lỗi của lần parse đó (`a` được kiểm tra trước `b`).
/// Dùng toán tử `?`, không viết `match`.
pub fn add_strs(a: &str, b: &str) -> Result<i64, ParseIntError> {
    let a = a.trim().parse::<i64>()?;

    let b = b.trim().parse::<i64>()?;

    Ok(a + b)
}

/// Bài 2: Chữ cái đầu của TỪ THỨ HAI trong câu, viết hoa.
/// Ví dụ "xin chào bạn" -> Some('C'), "ăn cơm" -> Some('C'), "xin" -> None, "" -> None.
/// Dùng `?` trên `Option` (không phải trên `Result`): gặp `None` thì hàm trả về `None` ngay.
/// Gợi ý: `char::to_uppercase()` trả về một iterator (xem bài 04, phần viết hoa đầu từ).
pub fn second_word_initial(s: &str) -> Option<char> {
    let word = s.split_whitespace().nth(1)?; // không có từ thứ 2 → trả về None ngay
    word.chars().next()?.to_uppercase().next()
}

/// Bài 3: Tổng các số trong một slice chuỗi (mỗi chuỗi có thể có khoảng trắng hai đầu).
/// Dừng ngay ở phần tử lỗi đầu tiên và trả về chính lỗi đó. Slice rỗng -> Ok(0).
/// Ví dụ ["1", " 2", "3 "] -> Ok(6), ["1", "x", "y"] -> lỗi của "x".
pub fn sum_strs(items: &[&str]) -> Result<i64, ParseIntError> {
    let mut sum = 0;
    for i in items {
        sum += i.trim().parse::<i64>()?;
    }

    Ok(sum)
}

// ═════════════════════════════════════════════════════════════════════════════
// Phần B: kiểu lỗi tự định nghĩa
// ═════════════════════════════════════════════════════════════════════════════

/// Mọi lỗi có thể xảy ra khi đọc file cấu hình ở các bài 4 đến 7.
#[derive(Debug, PartialEq)]
pub enum ConfigError {
    /// Dòng (đánh số từ 1) không có dấu '='.
    Syntax { line: usize },
    /// Khoá không nằm trong danh sách `host`, `port`, `debug`.
    UnknownKey { line: usize, key: String },
    /// Thiếu khoá bắt buộc (`host` hoặc `port`), chứa tên khoá.
    MissingKey(String),
    /// Giá trị không parse được thành số. Giữ lại lỗi gốc của std.
    InvalidNumber(ParseIntError),
    /// Giá trị không parse được thành bool. Giữ lại lỗi gốc của std.
    InvalidBool(ParseBoolError),
    /// Cổng dưới 1024 là cổng hệ thống, không cho phép.
    PortReserved(u16),
}

/// Bài 4: Viết `impl fmt::Display` để in lỗi cho người dùng đọc (`{}`), khác với `{:?}` dành
/// cho lập trình viên. Thông báo CHÍNH XÁC từng ký tự như sau (`{key:?}` in chuỗi kèm dấu nháy kép):
///
/// ```text
/// Syntax { line: 3 }                     -> dòng 3: thiếu dấu '='
/// UnknownKey { line: 2, key: "colour" }  -> dòng 2: khoá lạ "colour"
/// MissingKey("port")                     -> thiếu khoá "port"
/// InvalidNumber(e)                       -> số không hợp lệ: <e>
/// InvalidBool(e)                         -> giá trị bool không hợp lệ: <e>
/// PortReserved(80)                       -> cổng 80 nằm trong vùng hệ thống (dưới 1024)
/// ```
///
/// `<e>` là lỗi gốc in bằng `{e}` (chính `ParseIntError` cũng có Display).
/// Dùng `write!(f, "...")`, nó giống `format!` nhưng ghi vào `f` và trả về `fmt::Result`.
impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConfigError::Syntax { line } => write!(f, "dòng {line}: thiếu dấu '='"),
            ConfigError::UnknownKey { line, key } => write!(f, "dòng {line}: khoá lạ \"{key}\""),
            ConfigError::MissingKey(key) => write!(f, "thiếu khoá {key:?}"),
            ConfigError::InvalidNumber(e) => write!(f, "số không hợp lệ: {e}"),
            ConfigError::InvalidBool(e) => write!(f, "giá trị bool không hợp lệ: {e}"),
            ConfigError::PortReserved(port) => {
                write!(f, "cổng {port} nằm trong vùng hệ thống (dưới 1024)")
            }
        }
    }
}

// Khai báo "ConfigError là một kiểu lỗi chuẩn". Thân rỗng vì mọi method của `Error` đều có
// cài đặt mặc định. Có dòng này thì mới đưa được ConfigError vào `Box<dyn Error>` (bài 9).
impl Error for ConfigError {}

// ═════════════════════════════════════════════════════════════════════════════
// Phần C: `From` và `?` tự chuyển đổi lỗi
// ═════════════════════════════════════════════════════════════════════════════

/// Bài 5: Hai khối `impl From`, để `?` tự đổi lỗi của std thành `ConfigError`.
/// `ParseIntError` -> `InvalidNumber(e)`, `ParseBoolError` -> `InvalidBool(e)`.
/// Sau khi xong, trong hàm trả về `Result<_, ConfigError>` bạn viết được
/// `s.parse::<u16>()?` mà không cần `match` hay `map_err`.
impl From<ParseIntError> for ConfigError {
    fn from(e: ParseIntError) -> Self {
        ConfigError::InvalidNumber(e)
    }
}

impl From<ParseBoolError> for ConfigError {
    fn from(e: ParseBoolError) -> Self {
        ConfigError::InvalidBool(e)
    }
}

/// Bài 6: Đọc số cổng từ chuỗi (bỏ khoảng trắng hai đầu).
///
/// - Không parse được thành `u16` (kể cả "", "-1", "70000"): `InvalidNumber(lỗi gốc)`
/// - Số nhỏ hơn 1024: `PortReserved(số đó)`
/// - Ngược lại: `Ok(số đó)`
///
/// Ví dụ "8080" -> Ok(8080), "80" -> Err(PortReserved(80)), "abc" -> Err(InvalidNumber(..)).
/// Dùng `?` để lấy số, nhờ bài 5 mà lỗi tự đổi sang `ConfigError`.
pub fn parse_port(s: &str) -> Result<u16, ConfigError> {
    let port = s.trim().parse::<u16>()?;

    if port < 1024 {
        return Err(ConfigError::PortReserved(port));
    }

    Ok(port)
}

#[derive(Debug, PartialEq)]
pub struct Config {
    pub host: String,
    pub port: u16,
    pub debug: bool,
}

/// Bài 7: Đọc cấu hình từ nhiều dòng `khoá = giá trị`. Ví dụ:
///
/// ```text
/// # máy chủ phát triển
/// host = localhost
/// port = 8080
/// debug = true
/// ```
///
/// Quy tắc:
/// - Mỗi dòng bỏ khoảng trắng hai đầu. Dòng rỗng và dòng bắt đầu bằng `#` bị bỏ qua
///   (nhưng vẫn được tính vào số thứ tự dòng, bắt đầu từ 1).
/// - Tách tại dấu '=' ĐẦU TIÊN (`host=a=b` có giá trị là "a=b"), rồi bỏ khoảng trắng hai đầu
///   của cả khoá lẫn giá trị. Không có '=': `Syntax { line }`.
/// - `host`: chuỗi bất kỳ. `port`: qua `parse_port`. `debug`: `parse::<bool>()`, tức "true"/"false".
///   Khoá khác: `UnknownKey { line, key }`.
/// - Khoá xuất hiện nhiều lần thì giá trị cuối cùng thắng.
/// - Lỗi gặp ĐẦU TIÊN (theo thứ tự dòng) được trả về ngay.
/// - Đọc hết mà thiếu `host` thì `MissingKey("host")`, rồi mới đến `port`.
///   `debug` là tuỳ chọn, mặc định `false`.
///
/// Gợi ý: giữ `host` và `port` trong biến `Option`, cuối hàm dùng `.ok_or(...)?`.
pub fn parse_config(text: &str) -> Result<Config, ConfigError> {
    let mut host = None;
    let mut port = None;
    let mut debug = false;

    for (i, s) in text.lines().enumerate() {
        let line = i + 1; // enumerate đếm từ 0, đề bài đếm dòng từ 1
        let s = s.trim();

        if s.is_empty() || s.starts_with('#') {
            continue;
        }

        let Some((key, val)) = s.split_once('=') else {
            return Err(ConfigError::Syntax { line });
        };
        let key = key.trim();
        let val = val.trim();

        match key {
            "host" => host = Some(val.to_string()),
            "port" => port = Some(parse_port(val)?),
            "debug" => debug = val.parse::<bool>()?,
            _ => {
                return Err(ConfigError::UnknownKey {
                    line,
                    key: key.to_string(),
                });
            }
        }
    }

    Ok(Config {
        host: host.ok_or(ConfigError::MissingKey("host".to_string()))?,
        port: port.ok_or(ConfigError::MissingKey("port".to_string()))?,
        debug,
    })
}

// ═════════════════════════════════════════════════════════════════════════════
// Phần D: từ Option sang Result
// ═════════════════════════════════════════════════════════════════════════════

#[derive(Debug, PartialEq)]
pub enum ScoreError {
    /// Danh sách tên rỗng (không có gì để tính trung bình).
    NoNames,
    /// Tên không có trong bảng điểm.
    Unknown(String),
}

/// Bài 8: Điểm trung bình của các học sinh trong `names`, tra từ bảng `scores`.
/// Tên xuất hiện hai lần thì tính hai lần. `names` rỗng: `NoNames`.
/// Gặp tên đầu tiên không có trong bảng: `Unknown(tên đó)`.
///
/// `HashMap::get` trả về `Option`, còn hàm này trả về `Result`: dùng `.ok_or(...)` để đổi
/// `None` thành lỗi, rồi `?`.
///
/// Chú ý `scores: &HashMap<String, f64>` nhưng `names` chứa `&str`: `scores.get(tên_kiểu_&str)`
/// vẫn chạy (bài 04 đã dùng như vậy).
pub fn average_score(scores: &HashMap<String, f64>, names: &[&str]) -> Result<f64, ScoreError> {
    if names.is_empty() {
        return Err(ScoreError::NoNames);
    }

    let mut sum = 0f64;
    for name in names {
        let score = match scores.get(*name) {
            Some(p) => p,
            None => return Err(ScoreError::Unknown(name.to_string())),
        };

        sum += score;
    }

    Ok(sum / names.len() as f64)
}

// ═════════════════════════════════════════════════════════════════════════════
// Phần E: Box<dyn Error>
// ═════════════════════════════════════════════════════════════════════════════

/// Bài 9: Cộng các số cổng trong một dòng, ví dụ "8080, 3000,5432" -> Ok(16512).
///
/// Kiểu lỗi là `Box<dyn Error>`: "một lỗi nào đó, kiểu gì cũng được miễn là implement `Error`".
/// Hàm này có hai nguồn lỗi khác kiểu nhau, và `?` tự nhét cả hai vào `Box`:
///
/// - Dòng rỗng hoặc chỉ có khoảng trắng: `Err("không có cổng nào".into())`
///   (`.into()` đổi `&str` thành `Box<dyn Error>`).
/// - Mỗi phần tử (tách bằng ',') đi qua `parse_port(...)?`, nên lỗi là `ConfigError`.
///   "8080,,3000" lỗi vì phần tử rỗng ở giữa.
///
/// Test kiểm tra thông báo lỗi bằng `.to_string()`, tức là dùng lại Display ở bài 4.
pub fn sum_ports(line: &str) -> Result<u32, Box<dyn Error>> {
    if line.trim().is_empty() {
        return Err("không có cổng nào".into());
    }

    let mut sum = 0u32;
    for p in line.split(',') {
        let port = parse_port(p)?;
        sum += port as u32;
    }

    Ok(sum)
}

// ═════════════════════════════════════════════════════════════════════════════
// Phần F: tổng hợp
// ═════════════════════════════════════════════════════════════════════════════

#[derive(Debug, PartialEq)]
pub enum RpnError {
    /// Biểu thức không có token nào.
    Empty,
    /// Token không phải số và cũng không phải một trong `+ - * /`.
    UnknownToken(String),
    /// Toán tử cần hai toán hạng mà trong stack không đủ.
    StackUnderflow,
    /// Chia cho 0.
    DivisionByZero,
    /// Kết quả của một phép tính tràn `i64`.
    Overflow,
    /// Hết biểu thức mà stack còn từ hai giá trị trở lên (thiếu toán tử).
    TooManyValues,
}

/// Bài 10: Tính biểu thức hậu tố (Reverse Polish Notation), các token cách nhau bằng khoảng trắng.
/// Duyệt từ trái sang phải: gặp số thì push vào stack, gặp toán tử thì pop hai số
/// (số pop ĐẦU TIÊN là toán hạng bên phải), tính, rồi push kết quả.
///
/// ```text
/// "3 4 + 2 *"             -> 14      ((3 + 4) * 2)
/// "5 1 2 + 4 * + 3 -"     -> 14
/// "10 3 -"                -> 7       (10 - 3, không phải 3 - 10)
/// "7 2 /"                 -> 3       (chia nguyên)
/// "-3 4 *"                -> -12     ("-3" là số, "-" lẻ loi là toán tử)
/// ```
///
/// Lỗi gặp đầu tiên (từ trái sang phải) được trả về. Hết biểu thức: stack rỗng thì `Empty`,
/// đúng một giá trị thì đó là kết quả, nhiều hơn thì `TooManyValues`.
/// Dùng `checked_add/sub/mul/div` để bắt tràn số thành `Overflow` (chia cho 0 thì kiểm tra
/// riêng để trả về `DivisionByZero`). Phép toán nào cũng dùng `.pop().ok_or(...)?` để lấy toán hạng.
pub fn eval_rpn(expr: &str) -> Result<i64, RpnError> {
    let mut stack = Vec::new();

    for token in expr.split_whitespace() {
        // Mỗi nhánh cho ra một `Option<i64>`: `None` nghĩa là phép tính bị tràn số.
        let value = match token {
            "+" => {
                let (a, b) = pop_two(&mut stack)?;
                a.checked_add(b)
            }
            "-" => {
                let (a, b) = pop_two(&mut stack)?;
                a.checked_sub(b)
            }
            "*" => {
                let (a, b) = pop_two(&mut stack)?;
                a.checked_mul(b)
            }
            "/" => {
                let (a, b) = pop_two(&mut stack)?;
                if b == 0 {
                    return Err(RpnError::DivisionByZero);
                }
                a.checked_div(b) // chỉ còn tràn ở i64::MIN / -1
            }
            _ => {
                let Ok(n) = token.parse::<i64>() else {
                    return Err(RpnError::UnknownToken(token.to_string()));
                };
                Some(n)
            }
        };
        stack.push(value.ok_or(RpnError::Overflow)?);
    }

    match stack.as_slice() {
        [] => Err(RpnError::Empty),
        [x] => Ok(*x),
        _ => Err(RpnError::TooManyValues),
    }
}

/// Lấy hai toán hạng `(trái, phải)` từ đỉnh stack. Số pop đầu tiên là toán hạng bên phải.
fn pop_two(stack: &mut Vec<i64>) -> Result<(i64, i64), RpnError> {
    let b = stack.pop().ok_or(RpnError::StackUnderflow)?;
    let a = stack.pop().ok_or(RpnError::StackUnderflow)?;
    Ok((a, b))
}

// ═════════════════════════════════════════════════════════════════════════════
// Test
// ═════════════════════════════════════════════════════════════════════════════

#[cfg(test)]
mod tests {
    use super::*;

    // Lấy "lỗi gốc" của std để so sánh: `parse` thất bại thì `unwrap_err()` lấy ra lỗi.
    // (ParseIntError và ParseBoolError đều so sánh được bằng ==.)
    fn int_err(s: &str) -> ParseIntError {
        s.parse::<u16>().unwrap_err()
    }

    fn err_msg(line: &str) -> String {
        sum_ports(line).unwrap_err().to_string()
    }

    fn config_of(host: &str, port: u16, debug: bool) -> Config {
        Config {
            host: host.to_string(),
            port,
            debug,
        }
    }

    // ── Phần A ───────────────────────────────────────────────────────────────

    #[test]
    fn test_add_strs() {
        assert_eq!(add_strs("12", " 30 "), Ok(42));
        assert_eq!(add_strs("-5", "5"), Ok(0));
        assert_eq!(add_strs("9000000000", "9000000000"), Ok(18_000_000_000));
        // Lỗi của `a` được báo trước lỗi của `b`.
        assert_eq!(add_strs("x", "y"), Err("x".parse::<i64>().unwrap_err()));
        assert_eq!(add_strs("1", ""), Err("".parse::<i64>().unwrap_err()));
        assert!(add_strs("1.5", "2").is_err());
    }

    #[test]
    fn test_second_word_initial() {
        assert_eq!(second_word_initial("xin chào bạn"), Some('C'));
        assert_eq!(second_word_initial("ăn cơm"), Some('C'));
        assert_eq!(second_word_initial("  a   êm  "), Some('Ê'));
        assert_eq!(second_word_initial("xin"), None);
        assert_eq!(second_word_initial(""), None);
        assert_eq!(second_word_initial("   "), None);
    }

    #[test]
    fn test_sum_strs() {
        assert_eq!(sum_strs(&["1", " 2", "3 "]), Ok(6));
        assert_eq!(sum_strs(&[]), Ok(0));
        assert_eq!(sum_strs(&["-10", "4"]), Ok(-6));
        assert_eq!(
            sum_strs(&["1", "x", "y"]),
            Err("x".parse::<i64>().unwrap_err())
        );
        assert_eq!(
            sum_strs(&["1", "2", ""]),
            Err("".parse::<i64>().unwrap_err())
        );
    }

    // ── Phần B ───────────────────────────────────────────────────────────────

    #[test]
    fn test_config_error_display() {
        assert_eq!(
            ConfigError::Syntax { line: 3 }.to_string(),
            "dòng 3: thiếu dấu '='"
        );
        assert_eq!(
            ConfigError::UnknownKey {
                line: 2,
                key: "colour".to_string()
            }
            .to_string(),
            "dòng 2: khoá lạ \"colour\""
        );
        assert_eq!(
            ConfigError::MissingKey("port".to_string()).to_string(),
            "thiếu khoá \"port\""
        );
        assert_eq!(
            ConfigError::InvalidNumber(int_err("abc")).to_string(),
            "số không hợp lệ: invalid digit found in string"
        );
        assert_eq!(
            ConfigError::InvalidBool("yes".parse::<bool>().unwrap_err()).to_string(),
            "giá trị bool không hợp lệ: provided string was not `true` or `false`"
        );
        assert_eq!(
            ConfigError::PortReserved(80).to_string(),
            "cổng 80 nằm trong vùng hệ thống (dưới 1024)"
        );
    }

    // ── Phần C ───────────────────────────────────────────────────────────────

    #[test]
    fn test_from_std_errors() {
        let e: ConfigError = int_err("abc").into();
        assert_eq!(e, ConfigError::InvalidNumber(int_err("abc")));

        let e = ConfigError::from("yes".parse::<bool>().unwrap_err());
        assert_eq!(
            e,
            ConfigError::InvalidBool("yes".parse::<bool>().unwrap_err())
        );
    }

    #[test]
    fn test_parse_port() {
        assert_eq!(parse_port("8080"), Ok(8080));
        assert_eq!(parse_port("  3000\t"), Ok(3000));
        assert_eq!(parse_port("1024"), Ok(1024));
        assert_eq!(parse_port("65535"), Ok(65535));
        assert_eq!(parse_port("1023"), Err(ConfigError::PortReserved(1023)));
        assert_eq!(parse_port("80"), Err(ConfigError::PortReserved(80)));
        assert_eq!(parse_port("0"), Err(ConfigError::PortReserved(0)));
        assert_eq!(
            parse_port("abc"),
            Err(ConfigError::InvalidNumber(int_err("abc")))
        );
        assert_eq!(parse_port(""), Err(ConfigError::InvalidNumber(int_err(""))));
        assert_eq!(
            parse_port("-1"),
            Err(ConfigError::InvalidNumber(int_err("-1")))
        );
        // 70000 không vừa u16: lỗi tràn số cũng là ParseIntError.
        assert_eq!(
            parse_port("70000"),
            Err(ConfigError::InvalidNumber(int_err("70000")))
        );
    }

    #[test]
    fn test_parse_config_ok() {
        let text = "# máy chủ phát triển\nhost = localhost\nport = 8080\ndebug = true\n";
        assert_eq!(parse_config(text), Ok(config_of("localhost", 8080, true)));

        // debug mặc định false, có dòng trống, thụt lề, và khoá viết sát dấu '='.
        let text = "\n   host=example.com  \n\n  # chú thích\n port=  8443\n";
        assert_eq!(
            parse_config(text),
            Ok(config_of("example.com", 8443, false))
        );

        // Giá trị chứa dấu '=': chỉ tách ở dấu đầu tiên.
        assert_eq!(
            parse_config("host=a=b\nport=2000"),
            Ok(config_of("a=b", 2000, false))
        );

        // Khoá lặp lại: giá trị cuối cùng thắng.
        assert_eq!(
            parse_config("host=a\nhost=b\nport=2000\nport=3000\ndebug=true\ndebug=false"),
            Ok(config_of("b", 3000, false))
        );
    }

    #[test]
    fn test_parse_config_errors() {
        // Thiếu khoá: host được báo trước port.
        assert_eq!(
            parse_config(""),
            Err(ConfigError::MissingKey("host".to_string()))
        );
        assert_eq!(
            parse_config("port=2000"),
            Err(ConfigError::MissingKey("host".to_string()))
        );
        assert_eq!(
            parse_config("host=a"),
            Err(ConfigError::MissingKey("port".to_string()))
        );
        assert_eq!(
            parse_config("debug=true"),
            Err(ConfigError::MissingKey("host".to_string()))
        );

        // Số dòng tính cả dòng trống và dòng chú thích.
        assert_eq!(
            parse_config("host=a\nđây không phải dòng cấu hình"),
            Err(ConfigError::Syntax { line: 2 })
        );
        assert_eq!(
            parse_config("# c\n\nfoo"),
            Err(ConfigError::Syntax { line: 3 })
        );
        assert_eq!(
            parse_config("# c\n\ncolour = red"),
            Err(ConfigError::UnknownKey {
                line: 3,
                key: "colour".to_string()
            })
        );

        // Lỗi từ các hàm con được đổi sang ConfigError.
        assert_eq!(
            parse_config("host=a\nport=abc"),
            Err(ConfigError::InvalidNumber(int_err("abc")))
        );
        assert_eq!(
            parse_config("host=a\nport=80"),
            Err(ConfigError::PortReserved(80))
        );
        assert_eq!(
            parse_config("host=a\nport=2000\ndebug=yes"),
            Err(ConfigError::InvalidBool("yes".parse::<bool>().unwrap_err()))
        );

        // Lỗi đầu tiên theo thứ tự dòng thắng, kể cả khi sau đó còn thiếu khoá.
        assert_eq!(
            parse_config("debug=yes\nport=80"),
            Err(ConfigError::InvalidBool("yes".parse::<bool>().unwrap_err()))
        );
        assert_eq!(
            parse_config("port=80\ncolour=x"),
            Err(ConfigError::PortReserved(80))
        );
    }

    // ── Phần D ───────────────────────────────────────────────────────────────

    #[test]
    fn test_average_score() {
        let scores = HashMap::from([
            ("an".to_string(), 8.0),
            ("bình".to_string(), 6.0),
            ("chi".to_string(), 10.0),
        ]);
        assert_eq!(average_score(&scores, &["an", "bình"]), Ok(7.0));
        assert_eq!(average_score(&scores, &["chi"]), Ok(10.0));
        // Tên lặp thì tính lặp: (8 + 8 + 6 + 6) / 4.
        assert_eq!(
            average_score(&scores, &["an", "an", "bình", "bình"]),
            Ok(7.0)
        );
        assert_eq!(average_score(&scores, &[]), Err(ScoreError::NoNames));
        assert_eq!(
            average_score(&scores, &["an", "dũng", "eo"]),
            Err(ScoreError::Unknown("dũng".to_string()))
        );
        // Bảng rỗng và danh sách rỗng: NoNames được kiểm tra trước.
        assert_eq!(
            average_score(&HashMap::new(), &[]),
            Err(ScoreError::NoNames)
        );
    }

    // ── Phần E ───────────────────────────────────────────────────────────────

    #[test]
    fn test_sum_ports() {
        assert_eq!(sum_ports("8080, 3000,5432").unwrap(), 16512);
        assert_eq!(sum_ports("2000").unwrap(), 2000);

        assert_eq!(err_msg(""), "không có cổng nào");
        assert_eq!(err_msg("   "), "không có cổng nào");
        assert_eq!(
            err_msg("8080,80"),
            "cổng 80 nằm trong vùng hệ thống (dưới 1024)"
        );
        assert_eq!(
            err_msg("8080,abc"),
            "số không hợp lệ: invalid digit found in string"
        );
        assert_eq!(
            err_msg("8080,,3000"),
            "số không hợp lệ: cannot parse integer from empty string"
        );
        assert_eq!(
            err_msg("2000,70000"),
            "số không hợp lệ: number too large to fit in target type"
        );
    }

    // ── Phần F ───────────────────────────────────────────────────────────────

    #[test]
    fn test_eval_rpn() {
        assert_eq!(eval_rpn("3 4 + 2 *"), Ok(14));
        assert_eq!(eval_rpn("5 1 2 + 4 * + 3 -"), Ok(14));
        assert_eq!(eval_rpn("10 3 -"), Ok(7));
        assert_eq!(eval_rpn("7 2 /"), Ok(3));
        assert_eq!(eval_rpn("-7 2 /"), Ok(-3));
        assert_eq!(eval_rpn("-3 4 *"), Ok(-12));
        assert_eq!(eval_rpn("  42  "), Ok(42));
        assert_eq!(eval_rpn("1 2 - 3 -"), Ok(-4));

        assert_eq!(eval_rpn(""), Err(RpnError::Empty));
        assert_eq!(eval_rpn("   "), Err(RpnError::Empty));
        assert_eq!(eval_rpn("+"), Err(RpnError::StackUnderflow));
        assert_eq!(eval_rpn("1 +"), Err(RpnError::StackUnderflow));
        assert_eq!(eval_rpn("1 2 3 + + +"), Err(RpnError::StackUnderflow));
        assert_eq!(eval_rpn("1 2"), Err(RpnError::TooManyValues));
        assert_eq!(eval_rpn("1 2 3 +"), Err(RpnError::TooManyValues));
        assert_eq!(eval_rpn("10 0 /"), Err(RpnError::DivisionByZero));
        assert_eq!(eval_rpn("0 0 /"), Err(RpnError::DivisionByZero));
        assert_eq!(
            eval_rpn("2 x +"),
            Err(RpnError::UnknownToken("x".to_string()))
        );
        assert_eq!(
            eval_rpn("1.5 2 +"),
            Err(RpnError::UnknownToken("1.5".to_string()))
        );

        // Lỗi đầu tiên từ trái sang phải thắng.
        assert_eq!(eval_rpn("+ x"), Err(RpnError::StackUnderflow));
        assert_eq!(
            eval_rpn("x +"),
            Err(RpnError::UnknownToken("x".to_string()))
        );

        // Tràn số, kể cả trường hợp i64::MIN / -1.
        assert_eq!(eval_rpn("9223372036854775807 1 +"), Err(RpnError::Overflow));
        assert_eq!(
            eval_rpn("-9223372036854775808 1 -"),
            Err(RpnError::Overflow)
        );
        assert_eq!(eval_rpn("4611686018427387904 2 *"), Err(RpnError::Overflow));
        assert_eq!(
            eval_rpn("-9223372036854775808 -1 /"),
            Err(RpnError::Overflow)
        );
    }
}
