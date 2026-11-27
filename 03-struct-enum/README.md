# Bài 03: struct, enum, `match`, `Option` / `Result`

```bash
cargo run -p struct-enum     # xem demo (đọc song song với src/main.rs)
cargo test -p struct-enum    # làm bài tập trong src/exercises.rs
```

Tương ứng chương 5 và 6 của The Rust Book:
<https://doc.rust-lang.org/book/ch05-00-structs.html>,
<https://doc.rust-lang.org/book/ch06-00-enums.html>

`struct` thì quen thuộc. Phần mới là **enum mang dữ liệu** kết hợp với **`match` bắt buộc vét
cạn**. Hai thứ này thay thế cho null, exception, và cặp `tag` + `union` tự quản lý của C.

## So sánh nhanh với C / C++ / C# / Python

| Khái niệm                     | C / C++                              | C#                          | Python                   | Rust                                              |
|-------------------------------|--------------------------------------|-----------------------------|--------------------------|---------------------------------------------------|
| Gom dữ liệu                   | `struct` / `class`                   | `struct` / `class`          | `class` / `@dataclass`   | `struct`, method viết riêng trong `impl`          |
| Constructor                   | có                                   | có                          | `__init__`               | **không có**, quy ước viết `fn new(...) -> Self`  |
| `this` / `self`               | ngầm định                            | ngầm định                   | `self` tường minh        | `&self`, `&mut self` hoặc `self`, tường minh      |
| Method `const`                | `void f() const`                     | (không có)                  | (không có)               | `fn f(&self)`                                     |
| Static method                 | `static`                             | `static`                    | `@staticmethod`          | hàm trong `impl` không có `self`, gọi `Kiểu::f()` |
| Kế thừa                       | có                                   | có                          | có                       | **không có** (dùng trait, bài 06)                 |
| In để debug                   | tự viết `operator<<`                 | `ToString()` mặc định       | `__repr__` mặc định      | `#[derive(Debug)]` rồi `{:?}` / `{:#?}`           |
| So sánh `==`                  | tự viết `operator==`                 | so sánh tham chiếu (class)  | so sánh `id` mặc định    | `#[derive(PartialEq)]`                            |
| enum đơn giản                 | `enum` (thực chất là int)            | `enum` (thực chất là int)   | `enum.Enum`              | `enum`, là kiểu riêng, không tự ép sang số        |
| enum mang dữ liệu             | `struct { tag; union {...} }`, `std::variant` | (gần đây mới có)   | không có                 | `enum Shape { Circle { r: f64 }, Square(f64) }`   |
| `switch`                      | fall-through, không bắt buộc đủ case | không bắt buộc đủ case      | `match` (3.10+)          | `match`: **bắt buộc vét cạn**, không fall-through |
| Không có giá trị              | `NULL`, `nullptr`, `std::optional`   | `null`, `T?`                | `None`                   | `Option<T>`: `Some(x)` hoặc `None`                |
| Báo lỗi                       | mã lỗi / `errno` / exception         | exception                   | exception                | `Result<T, E>`: `Ok(x)` hoặc `Err(e)`             |
| Lấy giá trị, sai thì crash    | dereference `NULL` (UB)              | `NullReferenceException`    | `AttributeError`         | `.unwrap()` / `.expect("...")`: panic có thông báo|
| Giá trị mặc định              | `x ? x : 0`                          | `x ?? 0`                    | `x or 0`                 | `x.unwrap_or(0)`                                  |

## Ba điểm dễ vấp nhất

1. **Thứ tự nhánh trong `match` quan trọng.** Các nhánh được thử từ trên xuống, nhánh đầu tiên
   khớp sẽ thắng. Đặt `_` hoặc một nhánh rộng (`x if ...`) lên trước thì các nhánh sau không bao
   giờ chạy. Compiler sẽ cảnh báo `unreachable pattern`, đừng bỏ qua cảnh báo này.
2. **`match` trên giá trị thì move, trên tham chiếu thì mượn.** `match self { ... }` bên trong
   `fn f(&self)` cho bạn các biến kiểu `&T`, vì `self` đã là tham chiếu. Còn `match opt { Some(s) => ... }`
   với `opt: Option<String>` sẽ move `String` ra khỏi `opt`. Muốn giữ `opt` thì viết `match &opt`.
3. **Đừng `unwrap()` khắp nơi.** Nó tiện, nhưng mỗi `unwrap()` là một chỗ chương trình có thể
   panic. Trong bài tập, mọi `None` / `Err` đều phải được xử lý bằng `match`, `if let` hoặc
   `let ... else`. `unwrap()` chỉ nên dùng trong test, hoặc khi bạn chứng minh được là
   không thể có `None`.

## Bài tập

12 bài trong `src/exercises.rs`, chia bốn phần:

- **A. struct và impl** (bài 1 đến 3): `Rectangle` với method `&self`, `&mut self` và associated function.
- **B. enum và match** (bài 4 đến 6): quay hướng, tính diện tích theo từng loại hình, xếp loại bằng range pattern.
- **C. Option** (bài 7 đến 9): chia an toàn, tìm max, cộng hai `Option`.
- **D. Result** (bài 10 đến 12): parse tuổi, tài khoản ngân hàng, và một máy tính nhỏ.

Có ba bẫy cố ý:

- Bài 7 (`safe_divide`): ngoài chia cho 0, còn một phép chia `i32` nữa cũng làm panic.
- Bài 8 (`max_of`): test có slice toàn số âm, nên khởi tạo `max = 0` sẽ sai.
- Bài 10 (`parse_age`): `"300"` phải là `TooOld`. Nếu parse thẳng ra `u8` thì sẽ nhận `NotANumber`.

Bài 12 (`eval`) gom tất cả lại: tách chuỗi bằng `Option`, parse bằng `Result`, chọn phép toán
bằng `match` trên `&str`, và đổi `Option` của `checked_*` thành lỗi `Overflow`. Bạn sẽ thấy
phải viết rất nhiều `match ... { Err(..) => return Err(..), ... }`. Cứ viết đủ: bài 05 sẽ dùng
toán tử `?` để gói gọn đúng phần lặp lại này.

Làm xong thì nhờ review code để học cách viết chuẩn Rust hơn.
