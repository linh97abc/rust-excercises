# Tự học Rust

Mỗi bài là một crate trong Cargo workspace này: đọc code mẫu trong `src/main.rs`,
chạy thử, rồi làm bài tập trong `src/exercises.rs` cho đến khi tất cả test đều qua.

## Lộ trình

| #  | Thư mục                   | Chủ đề                                           | Trạng thái |
|----|---------------------------|--------------------------------------------------|------------|
| 01 | `01-basics`               | Biến, kiểu dữ liệu, hàm, điều khiển luồng        | ⬜ đang học |
| 02 | `02-ownership`            | Ownership, borrowing, slice                      | ⬜          |
| 03 | `03-struct-enum`          | struct, enum, `match`, `Option` / `Result`       | ⬜          |
| 04 | `04-collections`          | `Vec`, `String`, `HashMap`                       | ⬜          |
| 05 | `05-error-handling`       | Toán tử `?`, kiểu lỗi tự định nghĩa              | ⬜          |
| 06 | `06-traits-generics`      | Trait, generic, lifetime                         | ⬜          |
| 07 | `07-iterators-closures`   | Iterator, closure                                | ⬜          |
| 08 | `08-smart-pointers`       | `Box`, `Rc`, `RefCell`                           | ⬜          |
| 09 | `09-concurrency`          | Thread, channel, `Arc` / `Mutex`, async          | ⬜          |

## Lệnh hay dùng

```bash
cargo run -p basics                 # chạy demo bài 01 (-p = tên package)
cargo test -p basics                # chạy bài tập bài 01
cargo test -p basics fibonacci      # chỉ chạy các test có tên chứa "fibonacci"
cargo clippy -p basics              # linter: gợi ý cách viết đúng chất Rust hơn
cargo fmt                           # tự format code
rustc --explain E0384               # giải thích chi tiết một mã lỗi
```

## Mẹo

- Cài extension **rust-analyzer** cho VS Code để có gợi ý kiểu, báo lỗi ngay khi gõ và
  hiển thị kiểu được suy luận (inlay hints).
- Hãy **đọc kỹ thông báo lỗi** của compiler. Lỗi của Rust thường chỉ rõ cả cách sửa.
- Tài liệu chính: [The Rust Book](https://doc.rust-lang.org/book/),
  [Rust by Example](https://doc.rust-lang.org/rust-by-example/),
  thư viện chuẩn: `rustup doc --std` (đọc được offline).
