# Bài 01: Cơ bản

```bash
cargo run -p basics     # xem demo (đọc song song với src/main.rs)
cargo test -p basics    # làm bài tập trong src/exercises.rs
```

Tương ứng chương 3 của The Rust Book: <https://doc.rust-lang.org/book/ch03-00-common-programming-concepts.html>

## So sánh nhanh với C / C++ / C# / Python

| Khái niệm               | C / C++                 | C#                     | Python               | Rust                                       |
|-------------------------|-------------------------|------------------------|----------------------|--------------------------------------------|
| Biến hằng / biến đổi    | `const int x` / `int x` | `readonly` / mặc định  | không phân biệt       | `let x` (bất biến) / `let mut x`           |
| Suy luận kiểu           | `auto x = 5;`           | `var x = 5;`           | luôn luôn            | `let x = 5;`                               |
| Hằng compile-time       | `constexpr`             | `const`                | (quy ước viết hoa)   | `const MAX: u32 = 10;`                     |
| Ép kiểu số              | ngầm định / `(int)x`    | ngầm định nếu an toàn  | `int(x)`             | **luôn tường minh**: `x as i64`            |
| Tràn số nguyên có dấu   | UB                      | wrap (`unchecked`)     | không tràn           | debug: panic, release: wrap                |
| Biến chưa khởi tạo      | giá trị rác             | lỗi compile            | NameError            | lỗi compile nếu đọc trước khi gán          |
| Toán tử ba ngôi         | `c ? a : b`             | `c ? a : b`            | `a if c else b`      | `if c { a } else { b }`                    |
| `++` / `--`             | có                      | có                     | không                | **không**, dùng `+= 1`                     |
| Vòng lặp for            | `for(i=0;i<n;i++)`      | `for` / `foreach`      | `for i in range(n)`  | `for i in 0..n` (chỉ duyệt iterator)       |
| Vòng lặp vô hạn         | `while(1)`              | `while(true)`          | `while True`         | `loop { }` (có `break giá_trị`)            |
| Thoát vòng ngoài        | `goto` / cờ hiệu        | `goto` / cờ hiệu       | cờ hiệu              | `'outer: for ... { break 'outer; }`        |
| Mảng tĩnh               | `int a[5]`              | `int[]` (heap)         | (list)               | `let a: [i32; 5]`, có kiểm tra biên        |
| `void`                  | `void`                  | `void`                 | `None`               | `()` (unit)                                |
| Trả nhiều giá trị       | out-param / struct      | out / tuple            | tuple                | tuple `(a, b)`                             |
| Trả về trong hàm        | `return x;`             | `return x;`            | `return x`           | biểu thức cuối **không có `;`**            |
| In ra màn hình          | `printf("%d", x)`       | `$"{x}"`               | `f"{x}"`             | `println!("{x}")` (là macro, có dấu `!`)   |
| `char`                  | 1 byte                  | 2 byte (UTF-16)        | (str độ dài 1)       | 4 byte, một ký tự Unicode                  |

## Ba điểm dễ vấp nhất

1. **Dấu `;` có ý nghĩa.** `x + 1` là một biểu thức có giá trị, còn `x + 1;` là câu lệnh
   và có giá trị `()`. Lỡ thêm `;` ở dòng cuối hàm là lỗi `mismatched types` hay gặp nhất.
2. **Không có chuyển kiểu ngầm.** `i32 + i64` là lỗi compile. Nghe thì phiền, nhưng nhờ vậy
   cả một lớp bug của C không thể xảy ra.
3. **Shadowing không phải là gán lại.** `let x = x + 1;` tạo ra một biến mới. Ứng dụng
   thường gặp là đổi kiểu mà vẫn giữ tên, ví dụ chuỗi `input` → số `input`.

## Bài tập

10 bài trong `src/exercises.rs`, xếp từ dễ đến khó. Bài 3 (`is_prime`) và bài 2
(`fibonacci`) có một test cố ý đặt bẫy tràn số, hãy để ý thông báo panic.

Làm xong thì nhờ review code để học cách viết chuẩn Rust hơn.
