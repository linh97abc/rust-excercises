# Bài 05: Xử lý lỗi: `Result`, toán tử `?`, kiểu lỗi tự định nghĩa

```bash
cargo run -p error-handling     # xem demo (đọc song song với src/main.rs)
cargo test -p error-handling    # làm bài tập trong src/exercises.rs
```

Tương ứng chương 9 của The Rust Book:
<https://doc.rust-lang.org/book/ch09-00-error-handling.html>

Bài 03 bạn đã gặp `Result` và tự viết `match` cho từng lỗi. Bài này học cách làm gọn việc đó
(toán tử `?`), cách tạo kiểu lỗi của riêng mình, và khi nào thì dùng `panic!` thay vì `Result`.

> **Lưu ý về trait.** Bài này cần `impl fmt::Display for ...`, `impl From<A> for B`,
> `impl Error for ...`. Đó là trait, bài 06 mới học kỹ. Tạm coi chúng là công thức: "muốn kiểu
> của tôi làm được việc X thì viết khối impl này". Chữ ký của chúng đã có sẵn trong đề.

## So sánh nhanh với C / C++ / C# / Python

| Khái niệm                       | C                    | C++                       | C# / Python                 | Rust                                                  |
|---------------------------------|----------------------|---------------------------|-----------------------------|-------------------------------------------------------|
| Báo lỗi dự kiến được            | mã trả về, `errno`   | exception / `std::expected` | `throw` / `raise`         | trả về `Result<T, E>`                                 |
| Lỗi có hiện trên chữ ký hàm?    | không                | không (trừ `expected`)    | không                       | **có**: nằm ngay trong kiểu trả về                    |
| Bỏ quên không xử lý lỗi         | rất dễ               | exception tự bay lên      | exception tự bay lên        | warning `unused Result` (`#[must_use]`)               |
| Truyền lỗi lên người gọi        | `if (r < 0) return r;` | tự động (stack unwinding) | tự động                   | `expr?`, **thấy rõ tại chỗ**, chỉ thoát một tầng      |
| Bắt lỗi                         | kiểm tra mã trả về   | `try` / `catch`           | `try` / `except`            | `match`, `if let`, `?`                                |
| Lỗi lập trình (bug)             | UB / `abort`         | UB / exception            | exception                   | `panic!` (index sai, `unwrap` trên `None`, chia cho 0) |
| Kiểu lỗi tự định nghĩa          | enum mã lỗi          | class kế thừa `exception` | class kế thừa `Exception`   | `enum` + `impl Display` + `impl Error`                |
| Gói lỗi cũ vào lỗi mới          | tự làm               | `std::nested_exception`   | `InnerException` / `raise from` | `impl From<Cũ> for Mới`, và `source()`            |
| Hàm `main` báo lỗi              | `return 1;`          | `return 1;`               | exception chưa bắt, thoát với traceback | `fn main() -> Result<(), E>`, `Err` thì thoát mã 1 |

## Ba điểm dễ vấp nhất

1. **`?` chỉ chạy trong hàm trả về `Result` (hoặc `Option`), và không trộn hai loại.**
   Dùng `?` trong `main() { ... }` là lỗi E0277. Dùng `?` trên `Option` trong hàm trả về `Result`
   cũng lỗi. Đổi qua lại bằng `.ok_or(lỗi)` (Option sang Result) hoặc `.ok()` (Result sang Option).
2. **`?` đổi kiểu lỗi qua `From`, nên thiếu `impl From` là không biên dịch được.** Thông báo
   `the trait From<ParseIntError> is not implemented for MyError` nghĩa là: hoặc viết khối
   `impl From<ParseIntError> for MyError`, hoặc đổi tay bằng `.map_err(MyError::Parse)`.
3. **`{}` và `{:?}` khác nhau.** `{:?}` (Debug, do `derive`) dành cho lập trình viên và hiện cấu
   trúc: `Parse(ParseIntError { kind: InvalidDigit })`. `{}` (Display, tự viết) dành cho người
   dùng: `không đọc được số: invalid digit found in string`. Riêng `main` trả về `Err(e)` thì
   in bằng **Debug**, vì vậy chương trình thật thường tự bắt lỗi ở `main` rồi in bằng `{}`.

## Khi nào panic, khi nào Result?

- Dữ liệu đến từ ngoài chương trình (người dùng, file, mạng, tham số hàm công khai): **Result**.
- Điều kiện mà nếu sai thì chính code của bạn có bug (bất biến bị phá, nhánh "không thể tới"):
  **panic** (`expect("lý do")`, `assert!`, `unreachable!()`).
- Test, ví dụ, prototype: `unwrap()` thoải mái.
- Thư viện nên trả về enum lỗi riêng để người dùng `match`. Ứng dụng chỉ in lỗi rồi thoát thì
  `Box<dyn Error>` là đủ. Ngoài đời hay dùng hai crate `thiserror` (giảm code viết enum lỗi) và
  `anyhow` (như `Box<dyn Error>` nhưng thêm ngữ cảnh), bài này chưa cần crate ngoài.

## Bài tập

10 bài trong `src/exercises.rs`, chia sáu phần:

- **A. Toán tử `?`** (bài 1 đến 3): cộng hai số dạng chuỗi, chữ cái đầu từ thứ hai (`?` trên `Option`), tổng một danh sách.
- **B. Kiểu lỗi tự định nghĩa** (bài 4): viết `impl Display` cho enum `ConfigError`.
- **C. `From` và `?`** (bài 5 đến 7): `impl From` cho hai lỗi của std, rồi `parse_port` và `parse_config` đọc file cấu hình nhiều dòng.
- **D. Từ `Option` sang `Result`** (bài 8): điểm trung bình tra trong `HashMap` bằng `ok_or`.
- **E. `Box<dyn Error>`** (bài 9): hàm có hai nguồn lỗi khác kiểu.
- **F. Tổng hợp** (bài 10): máy tính hậu tố (RPN) với stack là `Vec`.

Các bẫy cố ý:

- Bài 2: không có từ thứ hai thì `None`, kể cả khi chuỗi chỉ toàn khoảng trắng. Từ thứ hai bắt đầu bằng
  `ă`, `ê` thì viết hoa phải ra `Ă`, `Ê`.
- Bài 6: `"70000"` và `"-1"` đều là lỗi parse (không vừa `u16`), còn `"80"` parse được nhưng bị từ chối.
  Hai loại lỗi này khác variant của `ConfigError`.
- Bài 7: số dòng trong lỗi tính **cả dòng trống và dòng chú thích**. Lỗi đầu tiên theo thứ tự dòng thắng,
  kể cả khi file còn thiếu khoá. `host=a=b` có giá trị là `a=b`.
- Bài 9: `"8080,,3000"` lỗi vì phần tử rỗng ở giữa, và `Display` ở bài 4 được dùng lại để so sánh thông báo.
- Bài 10: `"-3"` là số, `"-"` là toán tử. Số pop đầu tiên là toán hạng **bên phải** (`10 3 -` ra 7).
  `i64::MIN / -1` tràn số chứ không phải chia cho 0.

Làm xong thì nhờ review code để học cách viết chuẩn Rust hơn.
