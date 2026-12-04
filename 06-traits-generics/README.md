# Bài 06: Trait, generic, lifetime

```bash
cargo run -p traits-generics     # xem demo (đọc song song với src/main.rs)
cargo test -p traits-generics    # làm bài tập trong src/exercises.rs
```

Tương ứng chương 10 của The Rust Book (thêm một phần chương 17 và 19 về trait object và nạp chồng toán tử):
<https://doc.rust-lang.org/book/ch10-00-generics.html>

Bài 05 bạn đã viết `impl Display`, `impl From`, `impl Error` theo công thức. Bài này giải thích
công thức đó: trait là gì, vì sao `?` tự gọi được `From`, vì sao `Box<dyn Error>` chứa được mọi loại lỗi.
Sau đó là generic (viết một lần cho nhiều kiểu) và lifetime (cách compiler biết một tham chiếu còn hợp lệ).

## So sánh nhanh với C / C++ / C# / Python

| Khái niệm                     | C++                               | C#                              | Python                         | Rust                                                |
|-------------------------------|-----------------------------------|---------------------------------|--------------------------------|-----------------------------------------------------|
| Bộ method một kiểu cam kết có | lớp trừu tượng, concept (C++20)   | `interface`                     | `Protocol`, ABC, duck typing   | `trait`                                             |
| Implement                     | kế thừa, viết trong class         | `class A : IFoo`, viết trong class | kế thừa / chỉ cần có method | khối `impl Trait for A` riêng, tách khỏi struct     |
| Thêm method cho kiểu có sẵn   | không                             | extension method                | monkey patch                   | `impl TraitCủaBạn for i32`                          |
| Method có thân mặc định       | hàm virtual có thân               | default interface method        | method thường trong lớp cha    | default method trong trait                          |
| Kế thừa dữ liệu               | có                                | có                              | có                             | **không có**, dùng composition                      |
| Hàm generic                   | template, kiểm tra khi instantiate | generic, `where T : IFoo`      | không cần (duck typing)        | `fn f<T: Foo>`, kiểm tra ngay khi định nghĩa        |
| Cách biên dịch generic        | sinh code cho từng kiểu           | chia sẻ code (kiểu tham chiếu)  | không có                       | sinh code cho từng kiểu (monomorphization)          |
| Đa hình lúc chạy              | hàm `virtual`, vtable             | interface reference             | mọi lời gọi                    | `&dyn Trait`, `Box<dyn Trait>`, vtable              |
| Nạp chồng toán tử             | `operator+`                       | `static operator +`             | `__add__`                      | `impl Add for A` (`std::ops`)                       |
| Tham chiếu tới dữ liệu đã huỷ | biên dịch được, chạy thì UB       | không xảy ra (GC)               | không xảy ra (GC)              | **lỗi biên dịch** (borrow checker, lifetime)        |

## Ba điểm dễ vấp nhất

1. **Thân hàm generic chỉ được dùng những gì bound cho phép.** Khác template C++, Rust không
   "thử xem kiểu T có `>` không". Viết `item > best` với `T` trần là lỗi E0369, phải khai báo
   `T: PartialOrd`. Compiler thường gợi ý đúng bound cần thêm.
2. **Lifetime annotation không thay đổi thời gian sống của biến.** Nó chỉ mô tả "kết quả mượn từ
   tham số nào", và borrow checker **chỉ đọc chữ ký**, không đọc thân hàm. Vì vậy `longest(&s1, &s2)`
   không được sống lâu hơn `s2`, kể cả khi thực tế nó trả về `s1`.
3. **`&str` trả về từ method mặc định mượn từ `self`** (luật elision 3). Nếu struct chứa `&'a str`
   và bạn muốn kết quả sống lâu hơn struct, phải ghi rõ `-> &'a str` (phần 13 của demo, bài tập 12).

## Generic hay `dyn`?

- Mặc định dùng generic (`impl Trait` hoặc `<T: Trait>`): nhanh, compiler biết kiểu cụ thể.
- Dùng `dyn Trait` khi cần **trộn nhiều kiểu** trong một danh sách, hoặc **chọn kiểu lúc chạy**
  (hàm trả về Email hay Sms tuỳ tham số).
- Trait có method generic, hoặc method trả về `Self` (như `Clone`), không dùng được với `dyn`.

## Bài tập

12 bài trong `src/exercises.rs`, chia sáu phần:

- **A. Trait cơ bản** (bài 1, 2): implement `Shape` cho hình tròn, chữ nhật, tam giác, và viết method mặc định `describe`.
- **B. Hàm generic** (bài 3, 4): `largest<T: PartialOrd>` trả về `Option<&T>`, `compress<T: PartialEq + Clone>`.
- **C. Struct generic** (bài 5, 6): `Stack<T>`, khối `impl<T: PartialOrd>` riêng cho `max`, và `Display` cho `Stack<T>`.
- **D. Trait chuẩn và toán tử** (bài 7 đến 9): `+ - * +=` cho `Vec2`, `FromStr` và `Display` cho `Version`, `Ord` cho bảng xếp hạng.
- **E. Trait object** (bài 10): tổng diện tích và hình lớn nhất trong `&[&dyn Shape]`.
- **F. Lifetime** (bài 11, 12): dòng dài nhất, và bộ tách từ `Words<'a>` không copy chuỗi.

Các bẫy cố ý:

- Bài 1: tam giác cân là khi có hai cạnh bằng nhau ở **bất kỳ** cặp nào. Đều thì không tính là cân.
- Bài 3: bằng nhau thì phần tử **đầu tiên** thắng, test kiểm tra bằng địa chỉ. `'ă'` lớn hơn `'z'`.
- Bài 6: in bằng Display (`{}`) nên chuỗi không có dấu nháy, và `2.0_f64` in ra `2`.
- Bài 7: `3 * a` cần một impl riêng, vì vế trái là `i32`.
- Bài 8: `""` tách theo '.' cho **1** phần, `"1.2.3."` cho 4 phần. Chỉ bỏ chữ `v` thường, và chỉ một lần.
  Đếm phần trước, parse sau: `"a.b"` là `PartCount(2)`, không phải lỗi số.
- Bài 9: người "nhỏ hơn" theo `cmp` là người **đứng trước** trên bảng xếp hạng, tức là điểm cao hơn.
- Bài 11: đếm ký tự, không đếm byte. Trả về slice đã trim, và nó phải nằm trong `text` (không tạo String mới).
- Bài 12: `pos` tính theo byte. Test giữ nhiều từ trong `Vec` trong khi vẫn gọi `next_word`, và dùng từ
  sau khi `Words` đã bị huỷ: chỉ chạy được nhờ kiểu trả về `&'a str`.

Làm xong thì nhờ review code để học cách viết chuẩn Rust hơn.
