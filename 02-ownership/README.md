# Bài 02: Ownership, borrowing, slice

```bash
cargo run -p ownership     # xem demo (đọc song song với src/main.rs)
cargo test -p ownership    # làm bài tập trong src/exercises.rs
```

Tương ứng chương 4 của The Rust Book: <https://doc.rust-lang.org/book/ch04-00-understanding-ownership.html>

Đây là phần **không có ở ngôn ngữ nào bạn đã biết**, và là lý do Rust an toàn bộ nhớ mà
không cần garbage collector. Đừng vội: đọc kỹ demo và thử bỏ comment từng dòng ❌.

## So sánh nhanh với C / C++ / C# / Python

| Khái niệm                    | C / C++                          | C#                    | Python             | Rust                                          |
|------------------------------|----------------------------------|-----------------------|--------------------|-----------------------------------------------|
| Ai giải phóng bộ nhớ heap    | lập trình viên / RAII            | GC                    | GC (đếm tham chiếu)| owner, tự động khi ra khỏi scope              |
| `b = a` với chuỗi            | C++: copy sâu                    | cùng trỏ một đối tượng| cùng trỏ một đối tượng | **move**: `a` không còn dùng được          |
| Move tường minh              | `std::move(a)`, `a` vẫn dùng được| không có              | không có           | mặc định, compiler cấm dùng lại `a`           |
| Copy sâu                     | copy constructor (ngầm)          | tự viết / `Clone()`   | `copy.deepcopy`    | `.clone()`, luôn tường minh                   |
| Tham chiếu chỉ đọc           | `const T&` / `const T*`          | `in` / `readonly ref` | không có           | `&T`                                          |
| Tham chiếu để sửa            | `T&` / `T*`                      | `ref`                 | không có           | `&mut T`, tối đa một cái tại một thời điểm    |
| Con trỏ null                 | có                               | có                    | `None`             | **không có** (dùng `Option`, bài 03)          |
| Con trỏ treo (dangling)      | UB, compiler không báo           | không có (GC)         | không có (GC)      | lỗi compile                                   |
| Lấy giá trị qua tham chiếu   | `*p` / `p->x`                    | tự động               | tự động            | `*r`; gọi method thì tự động (`r.len()`)      |
| Một đoạn của mảng            | `int* p, size_t n` / `std::span` | `Span<T>`             | `a[1:4]` (copy!)   | `&a[1..4]`, kiểu `&[T]`, không copy           |
| Một đoạn của chuỗi           | `std::string_view`               | `ReadOnlySpan<char>`  | `s[1:4]` (copy!)   | `&s[1..4]`, kiểu `&str`, chỉ số là **byte**   |
| Truyền chuỗi chỉ để đọc      | `const std::string&`             | `string`              | `str`              | `&str` (không phải `&String`)                 |

## Ba điểm dễ vấp nhất

1. **Gán và truyền tham số là move**, trừ các kiểu `Copy` (số, bool, char, tuple/mảng của
   chúng). Gặp lỗi `E0382: borrow of moved value` thì tự hỏi: hàm này có thật sự cần quyền
   sở hữu không? Nếu chỉ đọc thì đổi tham số thành `&T`, nếu cần sửa thì `&mut T`.
   Chỉ dùng `.clone()` khi thật sự cần hai bản riêng.
2. **Nhiều người đọc XOR một người ghi.** Đang có `&s` mà còn được dùng về sau thì không mượn
   `&mut s` được, và ngược lại. "Còn được dùng" tính tới lần dùng cuối, không phải cuối scope,
   nên nhiều khi chỉ cần đổi thứ tự hai dòng code là hết lỗi.
3. **Chỉ số của `&str` là byte.** `"chào".len()` là 5 chứ không phải 4, và `&s[0..3]` sẽ panic
   nếu cắt vào giữa chữ `à`. Muốn duyệt theo ký tự thì dùng `.chars()`.

## Bài tập

11 bài trong `src/exercises.rs`. Bài 1 đến 7 luyện từng loại tham số (`&mut i32`, `&[i32]`,
`&mut [i32]`, `&str`, `String`, `&mut String`). Bài 8 đến 11 kết hợp slice với vòng lặp.

Có hai bẫy cố ý: bài 4 (`count_char`) có test với chữ tiếng Việt, nên duyệt theo byte sẽ sai.
Bài 9 (`reverse_in_place`) có test với slice rỗng, nên `xs.len() - 1` sẽ panic vì tràn `usize`.

Khi đang làm bài, `cargo clippy` có thể cảnh báo `ptr_arg` ở bài 7 (`exclaim_in_place`).
Cảnh báo này chỉ xuất hiện vì thân hàm còn là `todo!()` và sẽ biến mất khi bạn làm xong.

Làm xong thì nhờ review code để học cách viết chuẩn Rust hơn.
