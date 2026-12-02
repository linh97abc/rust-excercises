//! Bài 05 — Xử lý lỗi: `Result`, toán tử `?`, kiểu lỗi tự định nghĩa.
//!
//! Chạy demo:   cargo run -p error-handling
//! Làm bài tập: src/exercises.rs, rồi chạy `cargo test -p error-handling`
//!
//! Như các bài trước, thử bỏ comment các dòng ❌ để xem compiler báo lỗi gì.
//!
//! Lưu ý: bài này cần viết `impl Display for ...`, `impl From<...> for ...`. Đó là **trait**,
//! bài 06 mới học kỹ. Ở đây hãy coi chúng là công thức: "muốn kiểu của tôi làm được việc X thì
//! viết khối impl này". Bài 03 bạn đã gặp `#[derive(Debug)]` theo cách tương tự.

mod exercises;

use std::error::Error;
use std::fmt;
use std::num::ParseIntError;

// main cũng có thể trả về Result (xem phần 11). `Box<dyn Error>` là "lỗi kiểu nào cũng được" (phần 8).
fn main() -> Result<(), Box<dyn Error>> {
    panic_vs_result();
    propagate_by_hand();
    question_mark();
    question_mark_option();
    custom_error();
    from_and_question_mark();
    converting_results();
    box_dyn_error();
    error_source();
    closure_preview();
    main_returns_result()?;
    Ok(())
}

fn section(title: &str) {
    println!("\n=== {title} ===");
}

// ─────────────────────────────────────────────────────────────────────────────
fn panic_vs_result() {
    section("1. Hai loại lỗi: panic và Result");

    // Rust KHÔNG có exception (không có try / catch / throw). Lỗi chia làm hai loại:
    //
    //   Lỗi lập trình (bug):  index ngoài phạm vi, unwrap() trên None, chia cho 0, assert! sai.
    //     -> panic!. Thread dừng lại, in thông báo (thêm RUST_BACKTRACE=1 để xem call stack),
    //        chương trình thoát với mã 101. Không ai được kỳ vọng "bắt" và chạy tiếp.
    //
    //   Lỗi dự kiến được:  file không tồn tại, người dùng gõ sai, mạng đứt, parse thất bại.
    //     -> trả về Result<T, E>. Lỗi nằm NGAY TRONG KIỂU TRẢ VỀ, người gọi bắt buộc phải xử lý.
    //
    //                    C             C++               C#              Python         Rust
    //   lỗi dự kiến      mã trả về     exception         exception       exception      Result<T, E>
    //   lỗi lập trình    UB / abort    UB / exception    exception       exception      panic!
    //
    // Điểm khác biệt lớn nhất: ở C++/C#/Python, nhìn chữ ký hàm không biết nó có ném lỗi hay không.
    // Ở Rust, `fn read(s: &str) -> Result<i32, ParseIntError>` nói rõ ngay trên chữ ký.

    // Các cách gây panic bạn đã gặp:
    let v = [1, 2, 3];
    // let _ = v[10];                  // panic: index out of bounds: the len is 3 but the index is 10
    // let _: Option<i32> = None; None.unwrap();    // panic: called `Option::unwrap()` on a `None` value
    // let _ = 1 / (v.len() - 3);      // panic: attempt to divide by zero
    // assert_eq!(v.len(), 4);         // panic: assertion `left == right` failed
    // panic!("thông báo tự viết");
    println!("v.get(10) = {:?}  (get trả về Option nên không panic)", v.get(10));

    // Dùng unwrap()/expect() khi nếu sai thì đó là BUG của chương trình, không phải lỗi của input:
    let n: i32 = "42".parse().expect("hằng số này luôn parse được");
    println!("n = {n}");
    // `expect("lý do")` tốt hơn `unwrap()` vì thông báo panic nói rõ bạn đã giả định điều gì.
    // Với dữ liệu từ bên ngoài (người dùng, file, mạng) thì KHÔNG unwrap: trả về Result.

    // Họ hàng của panic!: unreachable!() (nhánh không thể xảy ra), todo!() (chưa viết, bạn đã
    // gặp trong bài tập), unimplemented!(). Cả ba đều panic khi chạy tới.
}

// ─────────────────────────────────────────────────────────────────────────────
// Truyền lỗi lên cho người gọi bằng tay: match, gặp Err thì return ngay.
#[allow(clippy::question_mark)] // clippy muốn viết `?` đây, đúng là điều phần 3 sắp làm
fn double_by_hand(s: &str) -> Result<i32, ParseIntError> {
    let n = match s.parse::<i32>() {
        Ok(n) => n,
        Err(e) => return Err(e), // không xử lý được ở đây, đẩy lên cho nơi gọi
    };
    Ok(n * 2)
}

fn propagate_by_hand() {
    section("2. Truyền lỗi bằng match (cách dài dòng)");

    println!("double_by_hand(\"21\") = {:?}", double_by_hand("21"));
    println!("double_by_hand(\"abc\") = {:?}", double_by_hand("abc"));

    // Mẫu `match x { Ok(v) => v, Err(e) => return Err(e) }` xuất hiện dày đặc trong mọi chương
    // trình, nên Rust có sẵn cú pháp ngắn cho nó: toán tử `?` (phần 3).
}

// ─────────────────────────────────────────────────────────────────────────────
fn double(s: &str) -> Result<i32, ParseIntError> {
    let n = s.parse::<i32>()?; // Ok(n) -> lấy n ra.  Err(e) -> return Err(e) ngay lập tức.
    Ok(n * 2)
}

// `?` dùng được nhiều lần trong một hàm, mỗi chỗ là một "lối thoát sớm" có thể xảy ra:
fn add(a: &str, b: &str) -> Result<i32, ParseIntError> {
    Ok(a.trim().parse::<i32>()? + b.trim().parse::<i32>()?) // lỗi của `a` được báo trước
}

fn question_mark() {
    section("3. Toán tử ?");

    // `expr?` là viết tắt của:
    //
    //     match expr {
    //         Ok(v)  => v,
    //         Err(e) => return Err(From::from(e)),   // From::from: xem phần 6
    //     }
    //
    // Khác exception ở chỗ: `?` nhìn thấy được tại chỗ, và nó KHÔNG nhảy qua nhiều tầng hàm.
    // Nó chỉ thoát khỏi hàm hiện tại và đưa lỗi cho nơi gọi, nơi gọi lại phải `?` hoặc match tiếp.
    println!("double(\"21\") = {:?}", double("21"));
    println!("double(\"abc\") = {:?}", double("abc"));
    println!("add(\"3\", \" 4\") = {:?}", add("3", " 4"));
    println!("add(\"3\", \"x\") = {:?}", add("3", "x"));

    // `?` chỉ dùng được trong hàm trả về Result (hoặc Option). Trong hàm trả về ():
    //
    //   fn main_cu() {
    //       let n = "5".parse::<i32>()?;   // ❌ error[E0277]: the `?` operator can only be used in a
    //   }                                  //    function that returns `Result` or `Option`
    //
    // Đó là lý do main ở đầu file này trả về `Result<(), Box<dyn Error>>`.

    // Không quên xử lý Result thì compiler cũng nhắc: `Result` có #[must_use].
    // double("5");   // ⚠️ warning: unused `Result` that must be used
    let _ = double("5"); // cố ý bỏ qua thì gán vào `_` để nói rõ "tôi biết, và tôi không quan tâm"
}

// ─────────────────────────────────────────────────────────────────────────────
// `?` cũng chạy trên Option: gặp None thì trả về None.
fn tld(email: &str) -> Option<&str> {
    let (_, domain) = email.split_once('@')?;
    let (_, tld) = domain.rsplit_once('.')?; // rsplit_once: tách ở dấu CUỐI CÙNG
    Some(tld)
}

// ❌ KHÔNG trộn được: dùng `?` trên Option trong hàm trả về Result (hoặc ngược lại).
//
//   fn bad(email: &str) -> Result<&str, String> {
//       let (name, _) = email.split_once('@')?;   // ❌ error[E0277]: the `?` operator can only be
//       Ok(name)                                  //    used on `Result`s ... in a function that returns `Result`
//   }
//
// Cần đổi qua lại thì dùng `.ok_or(lỗi)` (Option -> Result) hoặc `.ok()` (Result -> Option):
fn user_part(email: &str) -> Result<&str, String> {
    let (name, _) = email
        .split_once('@')
        .ok_or(String::from("thiếu dấu @"))?; // None -> Err("thiếu dấu @"), rồi `?` như thường
    Ok(name)
}

fn question_mark_option() {
    section("4. ? trên Option, và ok_or");

    println!("tld(\"an@mail.example.vn\") = {:?}", tld("an@mail.example.vn"));
    println!("tld(\"an@localhost\") = {:?}", tld("an@localhost"));
    println!("tld(\"khong-co-a-cong\") = {:?}", tld("khong-co-a-cong"));
    println!("user_part(\"an@x.vn\") = {:?}", user_part("an@x.vn"));
    println!("user_part(\"an\") = {:?}", user_part("an"));
}

// ─────────────────────────────────────────────────────────────────────────────
// Kiểu lỗi của riêng bạn: thường là một enum, mỗi variant là một cách thất bại.
#[derive(Debug)]
enum LoginError {
    EmptyName,
    TooShort { len: usize, min: usize },
    BadChar(char),
}

// Display quyết định `{}` in ra gì. Thông báo này dành cho NGƯỜI DÙNG đọc.
// (`{:?}` do derive(Debug) lo, dành cho lập trình viên.)
impl fmt::Display for LoginError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LoginError::EmptyName => write!(f, "tên đăng nhập đang trống"),
            LoginError::TooShort { len, min } => {
                write!(f, "tên quá ngắn: {len} ký tự, cần ít nhất {min}")
            }
            LoginError::BadChar(c) => write!(f, "ký tự {c:?} không được phép"),
        }
        // write! giống println!/format!, nhưng ghi vào `f` và trả về fmt::Result.
    }
}

// Khai báo "đây là một kiểu lỗi chuẩn". Thân rỗng vì mọi method của Error đều có sẵn mặc định.
// Có dòng này mới dùng được với Box<dyn Error> (phần 8) và các thư viện chờ `impl Error`.
impl Error for LoginError {}

fn validate_username(name: &str) -> Result<&str, LoginError> {
    const MIN: usize = 3;
    if name.is_empty() {
        return Err(LoginError::EmptyName);
    }
    let len = name.chars().count();
    if len < MIN {
        return Err(LoginError::TooShort { len, min: MIN });
    }
    for c in name.chars() {
        if !c.is_alphanumeric() && c != '_' {
            return Err(LoginError::BadChar(c));
        }
    }
    Ok(name)
}

fn custom_error() {
    section("5. Kiểu lỗi tự định nghĩa: enum + Display + Error");

    for name in ["linh_97", "", "ab", "an binh", "đạt🦀"] {
        match validate_username(name) {
            Ok(n) => println!("{n:?}: hợp lệ"),
            // `{}` dùng Display, `{:?}` dùng Debug.
            Err(e) => println!("{name:?}: {e}   [debug: {e:?}]"),
        }
    }

    // Vì sao dùng enum thay vì String làm kiểu lỗi?
    //  - Người gọi `match` được trên từng loại lỗi, không phải đoán chuỗi.
    //  - Mỗi variant mang đúng dữ liệu của nó (TooShort có len và min).
    //  - Compiler kiểm tra match có phủ hết các lỗi hay không (như bài 03).
    //  - Thêm variant mới thì mọi match thiếu đều báo lỗi biên dịch, không bỏ sót chỗ nào.
}

// ─────────────────────────────────────────────────────────────────────────────
// Một hàm hay gặp nhiều nguồn lỗi khác kiểu nhau (parse, kiểm tra nghiệp vụ...).
// Gom tất cả vào một enum, và bọc luôn lỗi gốc của std để không mất thông tin.
#[derive(Debug)]
enum AppError {
    Parse(ParseIntError),
    Negative(i64),
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AppError::Parse(e) => write!(f, "không đọc được số: {e}"),
            AppError::Negative(n) => write!(f, "{n} là số âm"),
        }
    }
}

// Ở đây ta ghi đè `source()`: "lỗi này do lỗi nào gây ra?". Dùng ở phần 9.
impl Error for AppError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            AppError::Parse(e) => Some(e),
            AppError::Negative(_) => None,
        }
    }
}

// "AppError có thể được tạo ra từ ParseIntError". Dòng này là chìa khoá để `?` tự đổi kiểu lỗi.
impl From<ParseIntError> for AppError {
    fn from(e: ParseIntError) -> Self {
        AppError::Parse(e)
    }
}

fn parse_positive(s: &str) -> Result<i64, AppError> {
    // s.parse::<i64>() trả về Result<i64, ParseIntError>, mà hàm này trả về Result<_, AppError>.
    // `?` thấy hai kiểu lỗi khác nhau thì tự gọi `AppError::from(e)`. Không cần match, không cần map_err.
    let n = s.trim().parse::<i64>()?;
    if n < 0 {
        return Err(AppError::Negative(n));
    }
    Ok(n)
}

fn from_and_question_mark() {
    section("6. From: để ? tự đổi kiểu lỗi");

    println!("parse_positive(\" 12 \") = {:?}", parse_positive(" 12 "));
    println!("parse_positive(\"abc\") = {:?}", parse_positive("abc"));
    println!("parse_positive(\"-4\") = {:?}", parse_positive("-4"));
    if let Err(e) = parse_positive("abc") {
        println!("hiển thị cho người dùng: {e}");
    }

    // Nếu KHÔNG có impl From, `?` báo lỗi biên dịch:
    //   error[E0277]: `?` couldn't convert the error to `AppError`
    //   the trait `From<ParseIntError>` is not implemented for `AppError`
    // Thử xoá khối `impl From<ParseIntError> for AppError` ở trên để xem.

    // Cách thủ công tương đương, hữu ích khi muốn chuyển kiểu lỗi mà không viết impl From.
    // `AppError::Parse` là một variant có một tham số, nên dùng được như một hàm (ParseIntError) -> AppError:
    let n: Result<i64, AppError> = "x".parse::<i64>().map_err(AppError::Parse);
    println!("map_err(AppError::Parse) = {n:?}");
}

// ─────────────────────────────────────────────────────────────────────────────
fn converting_results() {
    section("7. Đổi qua lại giữa Option và Result");

    // Các method quen thuộc từ bài 03, nay gom lại:
    let ok: Result<i32, String> = Ok(5);
    let bad: Result<i32, String> = Err(String::from("hỏng"));

    // Result -> Option (bỏ thông tin lỗi)
    println!("ok.ok() = {:?}, bad.ok() = {:?}", ok.clone().ok(), bad.clone().ok());
    // Option -> Result (thêm thông tin lỗi)
    println!("Some(1).ok_or(\"thiếu\") = {:?}", Some(1).ok_or("thiếu"));
    println!("None::<i32>.ok_or(\"thiếu\") = {:?}", None::<i32>.ok_or("thiếu"));

    // Giá trị dự phòng khi có lỗi:
    println!("bad.unwrap_or(0) = {}", bad.clone().unwrap_or(0));
    println!("bad.unwrap_or_default() = {}", bad.clone().unwrap_or_default()); // mặc định của i32 là 0

    // Kiểm tra mà không lấy giá trị ra:
    println!("ok.is_ok() = {}, bad.is_err() = {}", ok.is_ok(), bad.is_err());

    // Muốn đọc giá trị trong nhánh Ok (hoặc Err) mà không cần match đầy đủ thì dùng if let:
    if let Err(msg) = &bad {
        println!("bad có lỗi: {msg}");
    }

    // Đổi kiểu lỗi: map_err nhận một hàm biến lỗi cũ thành lỗi mới. Truyền thẳng tên variant được
    // (xem phần 6). Biến đổi phức tạp hơn thì viết closure (bài 07).

    // Tóm tắt "Option hay Result?": thiếu giá trị mà chẳng có gì đáng nói về lý do (tìm trong map,
    // phần tử đầu của list rỗng) thì Option. Cần giải thích vì sao thất bại thì Result.
}

// ─────────────────────────────────────────────────────────────────────────────
// Box<dyn Error>: "một lỗi nào đó, kiểu gì cũng được miễn là implement Error".
// Hợp với chương trình nhỏ, hàm main, script, và prototype: khỏi định nghĩa enum lỗi.
fn load(s: &str) -> Result<i64, Box<dyn Error>> {
    let n: i64 = s.trim().parse()?; // ParseIntError -> Box<dyn Error>
    if n < 0 {
        return Err(AppError::Negative(n).into()); // AppError -> Box<dyn Error>
    }
    if n == 0 {
        return Err(format!("{n} không hợp lệ ở đây").into()); // String -> Box<dyn Error>
    }
    if n > 1000 {
        return Err("quá lớn".into()); // &str -> Box<dyn Error>
    }
    Ok(n)
}

fn box_dyn_error() {
    section("8. Box<dyn Error>");

    // `dyn Error` nghĩa là "một giá trị thuộc kiểu NÀO ĐÓ có implement Error, chưa biết kiểu nào
    // lúc biên dịch", gần với interface / abstract base class. Box là con trỏ sở hữu giá trị đó
    // trên heap. Cả hai sẽ học ở bài 06 (trait object) và bài 08 (Box).
    for s in ["50", "abc", "-3", "0", "5000"] {
        match load(s) {
            Ok(n) => println!("load({s:?}) = Ok({n})"),
            Err(e) => println!("load({s:?}) = Err: {e}"),
        }
    }

    // Đánh đổi: mất thông tin kiểu. Muốn biết nó có phải AppError không thì phải "ép ngược":
    if let Err(e) = load("-3") {
        match e.downcast_ref::<AppError>() {
            Some(app) => println!("đúng là AppError: {app:?}"),
            None => println!("không phải AppError"),
        }
    }
    // Vì vậy: thư viện (code người khác gọi và cần match) thì dùng enum riêng như AppError.
    // Ứng dụng (chỉ in lỗi ra rồi thoát) thì Box<dyn Error> là đủ.
    // Hai crate ngoài thường dùng trong thực tế: `thiserror` (viết enum lỗi ít code hơn, tự sinh
    // Display và From) và `anyhow` (Box<dyn Error> kèm thêm ngữ cảnh). Bài này chưa dùng crate ngoài.
}

// ─────────────────────────────────────────────────────────────────────────────
fn error_source() {
    section("9. source(): chuỗi nguyên nhân");

    // Khi AppError bọc ParseIntError, `source()` trả về lỗi bọc bên trong.
    // Duyệt từ lỗi ngoài cùng vào tận gốc, giống "caused by:" / InnerException:
    let err = parse_positive("abc").unwrap_err();
    let mut current: Option<&dyn Error> = Some(&err);
    let mut depth = 0;
    while let Some(e) = current {
        println!("{}- {e}", "  ".repeat(depth));
        current = e.source();
        depth += 1;
    }
    // Quy ước: Display của lỗi ngoài chỉ nói phần của mình, còn nguyên nhân gốc lấy qua source().
    // (Trong demo trên AppError::Parse vừa in e trong Display vừa trả về e qua source() nên bị
    // lặp. Trong thực tế chọn một trong hai.)
}

// ─────────────────────────────────────────────────────────────────────────────
fn closure_preview() {
    section("10. Xem trước bài 07: closure và iterator với Result");

    // Chưa cần hiểu chi tiết, chỉ để biết trước khả năng này. Bài 07 sẽ giải thích.
    let inputs = ["1", "2", "3"];
    let all: Result<Vec<i32>, ParseIntError> = inputs.iter().map(|s| s.parse::<i32>()).collect();
    println!("{all:?}"); // Ok([1, 2, 3])

    let inputs = ["1", "x", "3"];
    let all: Result<Vec<i32>, ParseIntError> = inputs.iter().map(|s| s.parse::<i32>()).collect();
    println!("{all:?}"); // Err(..): dừng ở phần tử lỗi đầu tiên, không phải duyệt hết rồi mới báo

    // Và những cách ngắn gọn hơn với closure:
    let n = "abc".parse::<i32>().unwrap_or_else(|e| {
        println!("parse lỗi ({e}), dùng giá trị dự phòng");
        -1
    });
    println!("unwrap_or_else = {n}");
    let m = "20".parse::<i32>().map(|x| x + 1);
    println!("map = {m:?}");
}

// ─────────────────────────────────────────────────────────────────────────────
fn main_returns_result() -> Result<(), Box<dyn Error>> {
    section("11. main trả về Result");

    // main trả về Err thì chương trình in "Error: {lỗi:?}" (dùng Debug!) ra stderr và thoát với mã 1.
    // Nhờ vậy `?` dùng được ngay trong main, thay vì match rồi std::process::exit(1) như C.
    let n = load("42")?;
    println!("load(\"42\")? = {n}");

    // Thử bỏ comment dòng sau, rồi chạy lại và xem `echo $?`:
    // load("abc")?;
    // stderr: Error: ParseIntError { kind: InvalidDigit }       mã thoát: 1

    Ok(())
}
