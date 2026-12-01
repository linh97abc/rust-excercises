# Bài 04: Collections: `Vec`, `String`, `HashMap`

```bash
cargo run -p collections     # xem demo (đọc song song với src/main.rs)
cargo test -p collections    # làm bài tập trong src/exercises.rs
```

Tương ứng chương 8 của The Rust Book:
<https://doc.rust-lang.org/book/ch08-00-common-collections.html>

Ba kiểu này bạn đã gặp ở mọi ngôn ngữ. Cái mới là chúng **sở hữu** dữ liệu bên trong, nên mọi
quy tắc ownership và borrowing của bài 02 đều áp dụng lên chúng. Nhờ vậy cả một nhóm lỗi quen
thuộc (iterator invalidation, sửa dict trong lúc duyệt) bị chặn ngay lúc biên dịch.

## So sánh nhanh với C / C++ / C# / Python

| Khái niệm                     | C++                               | C#                          | Python                     | Rust                                                     |
|-------------------------------|-----------------------------------|-----------------------------|----------------------------|----------------------------------------------------------|
| Mảng động                     | `std::vector<T>`                  | `List<T>`                   | `list`                     | `Vec<T>`, tạo nhanh bằng `vec![1, 2, 3]`                 |
| `v[i]` ngoài phạm vi          | UB                                | `ArgumentOutOfRangeException` | `IndexError`             | panic. Muốn an toàn thì `v.get(i)` trả về `Option<&T>`   |
| Lấy phần tử cuối ra           | `pop_back()` (rỗng thì UB)        | `RemoveAt(Count - 1)`       | `pop()` (rỗng thì lỗi)     | `pop()` trả về `Option<T>`                               |
| Sửa vector khi đang duyệt     | UB (iterator invalidation)        | exception lúc chạy          | hành vi lạ / lỗi lúc chạy  | **lỗi biên dịch** E0502                                  |
| Chuỗi                         | `std::string` (byte tuỳ ý)        | `string` (UTF-16, bất biến) | `str` (bất biến)           | `String` (UTF-8, sở hữu) và `&str` (mượn)                |
| `s.len()`                     | số byte                           | số đơn vị UTF-16            | số ký tự                   | **số byte**. Số ký tự là `s.chars().count()`             |
| `s[i]`                        | byte thứ i                        | đơn vị UTF-16 thứ i         | ký tự thứ i                | **không có**. Dùng `s.chars()`, `s.bytes()`, slice theo byte |
| Nối chuỗi                     | `a + b`                           | `a + b`, `$"..."`           | `a + b`, f-string          | `push_str`, `a + &b` (move `a`), `format!(...)`          |
| Bảng băm                      | `std::unordered_map`              | `Dictionary<K, V>`          | `dict`                     | `HashMap<K, V>` (phải `use std::collections::HashMap`)   |
| Tra key không có              | `map[k]` **tự chèn** mặc định     | `KeyNotFoundException`      | `KeyError`                 | `map.get(k)` trả về `Option<&V>`; `map[k]` thì panic     |
| Đếm tần suất                  | `++map[k]`                        | `TryGetValue` rồi gán       | `d[k] = d.get(k, 0) + 1`   | `*map.entry(k).or_insert(0) += 1`                        |
| Thứ tự duyệt map              | không xác định                    | không xác định              | thứ tự chèn (3.7+)         | **ngẫu nhiên, đổi mỗi lần chạy**                         |

## Ba điểm dễ vấp nhất

1. **String tính theo byte, không theo ký tự.** `"Việt".len()` là 6, không phải 4. Slice
   `&s[a..b]` cũng tính theo byte, và cắt vào giữa một ký tự nhiều byte (`ệ`, `ơ`, `🦀`) là
   panic lúc chạy. Với tiếng Việt thì lỗi này gặp ngay. Khi cần làm việc theo ký tự, dùng
   `chars()` để duyệt, `char_indices()` để biết ký tự bắt đầu ở byte nào.
2. **Không move được phần tử ra khỏi Vec bằng index.** `let s = names[0];` với `Vec<String>` là
   lỗi E0507. Chọn một trong: mượn (`&names[0]`), clone (`names[0].clone()`), hoặc lấy hẳn ra
   (`names.remove(0)`, `names.pop()`, hay `for s in names` để lấy tất cả).
3. **Đừng phụ thuộc vào thứ tự duyệt HashMap.** Nó ngẫu nhiên theo từng lần chạy, nên code dựa
   vào thứ tự đó có thể qua test lần này rồi trượt lần sau. Cần thứ tự thì gom key vào Vec rồi
   `sort()`, hoặc duyệt lại dữ liệu gốc (chuỗi, slice) vốn có thứ tự.

## Bài tập

12 bài trong `src/exercises.rs`, chia bốn phần:

- **A. Vec** (bài 1 đến 4): cộng dồn, bỏ trùng giữ thứ tự, xoay mảng, trộn hai mảng đã sắp xếp.
- **B. String và UTF-8** (bài 5 đến 8): đảo thứ tự từ, cắt n ký tự đầu, viết hoa đầu từ, nén run-length.
- **C. HashMap** (bài 9 đến 11): đếm từ, ký tự xuất hiện nhiều nhất, nhóm từ theo độ dài.
- **D. Tổng hợp** (bài 12): struct `Inventory` quản lý kho hàng, bọc một `HashMap` và trả về `Result`.

Các bẫy cố ý:

- Bài 3 (`rotate_left`): Vec rỗng (đừng `% 0`), và `k = 1_000_000_000` (xoay từng bước sẽ rất chậm).
- Bài 6 (`first_n_chars`): `&s[..n]` cắt theo byte, sẽ panic với `"Tiếng Việt"`.
- Bài 7 (`capitalize_words`): `'ß'.to_uppercase()` là `"SS"`, nên `to_uppercase()` của `char`
  không trả về một `char`.
- Bài 10 (`most_frequent_char`): khi hoà nhau, nếu bạn chọn bằng cách duyệt HashMap thì test sẽ
  **lúc qua lúc không**. Chạy test vài lần để chắc chắn.
- Bài 11 (`group_by_length`): độ dài tính bằng số ký tự, `"ăn"` là 2 chứ không phải 3.
- Bài 12 (`report`): sort các dòng `"tên: số lượng"` đã format khác với sort theo tên.

Bài 12 có một **bất biến** cần giữ: kho không bao giờ chứa mặt hàng có số lượng 0. Field `items`
để private chính là để chỉ các method của `Inventory` mới sửa được nó, giống `private` trong
C++/C#. Lúc làm bài 12d, bạn sẽ gặp borrow checker: đang giữ `&mut u32` lấy từ `get_mut` thì có
gọi `self.items.remove(...)` được không? Thử xem compiler nói gì, rồi nghĩ cách sắp xếp lại code.

Làm xong thì nhờ review code để học cách viết chuẩn Rust hơn.
