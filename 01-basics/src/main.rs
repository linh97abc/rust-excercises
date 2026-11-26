//! Bài 01 — Cơ bản: biến, kiểu dữ liệu, hàm, điều khiển luồng.
//!
//! Chạy demo:   cargo run -p basics
//! Làm bài tập: src/exercises.rs, rồi chạy `cargo test -p basics`
//!
//! Đọc code từ trên xuống, mỗi hàm là một chủ đề. Thử bỏ comment các dòng
//! đánh dấu ❌ để xem compiler báo lỗi gì. Lỗi của Rust rất dễ đọc,
//! đọc lỗi là một phần quan trọng của việc học.

mod exercises;

fn main() {
    variables();
    scalar_types();
    integer_overflow();
    compound_types();
    functions_and_expressions();
    control_flow();
}

// `&str` là "chuỗi mượn" (gần giống `const char*` nhưng có độ dài và luôn là UTF-8 hợp lệ).
// Bài 02 sẽ giải thích kỹ dấu `&`.
fn section(title: &str) {
    println!("\n=== {title} ===");
}

// ─────────────────────────────────────────────────────────────────────────────
fn variables() {
    section("1. Biến & tính bất biến");

    // Mặc định BẤT BIẾN, ngược với C/C++/C# (ở đó phải tự thêm const/readonly).
    let x = 5; // kiểu được suy luận là i32 (như `auto` / `var`)
    // x = 6;  // ❌ error[E0384]: cannot assign twice to immutable variable
    let mut y = 10; // muốn thay đổi thì phải ghi rõ `mut`
    y += x;
    println!("x = {x}, y = {y}"); // giống f-string Python / $"..." C#

    // Shadowing: `let` lại cùng tên tạo ra biến MỚI, được phép khác kiểu.
    // Đây không phải gán lại: biến cũ vẫn bất biến, chỉ bị "che" đi.
    let spaces = "   "; // &str
    let spaces = spaces.len(); // usize: cùng tên nhưng khác kiểu
    println!("spaces = {spaces}");

    // Hằng số: bắt buộc ghi kiểu, giá trị phải tính được lúc compile (như constexpr).
    // Quy ước đặt tên: SCREAMING_SNAKE_CASE. Dấu `_` trong số chỉ để dễ đọc.
    const MAX_POINTS: u32 = 100_000;
    println!("MAX_POINTS = {MAX_POINTS}");

    // Khai báo trước, gán sau: được phép, nhưng compiler kiểm tra mọi nhánh đều gán
    // trước khi đọc. Không bao giờ có "giá trị rác" như biến cục bộ trong C.
    // (Thực tế nên viết `let z = if y > 10 { 1 } else { 2 };`, xem phần 6.
    //  `cargo clippy` sẽ gợi ý như vậy, nên dòng dưới tắt cảnh báo đó cho ví dụ này.)
    #[allow(clippy::needless_late_init)]
    let z: i32;
    if y > 10 {
        z = 1;
    } else {
        z = 2;
    }
    println!("z = {z}");

    // Biến không dùng sẽ bị cảnh báo; đặt tên bắt đầu bằng `_` để tắt cảnh báo.
    let _unused = 42;
}

// ─────────────────────────────────────────────────────────────────────────────
fn scalar_types() {
    section("2. Kiểu vô hướng (scalar)");

    // Số nguyên: i8 i16 i32 i64 i128 isize | u8 u16 u32 u64 u128 usize
    // Kích thước cố định trên mọi nền tảng (không như `int`/`long` của C).
    // isize/usize có kích thước bằng con trỏ (như ptrdiff_t/size_t). Chỉ số mảng luôn là usize.
    let a: i64 = -42;
    let b: u8 = 255;
    let hex = 0xff;
    let bin = 0b1010_1010;
    let byte = b'A'; // u8 = 65
    let big = 1_000_000u64; // hậu tố kiểu ngay sau số
    println!("a={a} b={b} hex={hex} bin={bin} byte={byte} big={big}");

    // Số thực: f32, f64 (mặc định là f64)
    let g = 9.81;
    println!("g = {g:.1}, g^2 = {:.3}", g * g); // {:.N} = N chữ số thập phân

    // KHÔNG có ép kiểu ngầm, kể cả i32 → i64 vốn "an toàn". Phải dùng `as` (như static_cast).
    let n: i32 = 7;
    let m: i64 = 3;
    let sum = n as i64 + m; // ❌ `n + m` lỗi: mismatched types
    let ratio = n as f64 / 2.0; // 7 / 2 là chia nguyên = 3
    println!("sum = {sum}, 7/2 = {}, 7.0/2 = {ratio}", n / 2);
    // Lưu ý: `as` có thể cắt bớt bit một cách im lặng: 300i32 as u8 == 44.
    println!("300 as u8 = {}", 300i32 as u8);

    // bool chỉ có true/false. Số KHÔNG dùng làm điều kiện được: `if 1 {}` là lỗi.
    let ok: bool = sum > 5;

    // char có 4 byte, là một ký tự Unicode (khác `char` 1 byte của C, giống `char32_t`).
    let c = 'ệ';
    let crab = '🦀';
    println!(
        "ok={ok}, c={c}, crab={crab}, size_of::<char>() = {}",
        std::mem::size_of::<char>()
    );
}

// ─────────────────────────────────────────────────────────────────────────────
fn integer_overflow() {
    section("3. Tràn số nguyên");

    // C: tràn số có dấu là undefined behavior. Rust thì:
    //   - build debug (`cargo run`):            panic "attempt to add with overflow"
    //   - build release (`cargo run --release`): quấn vòng (wrap), như cộng modulo 2^n
    // Khi tràn số là chuyện có thể xảy ra, hãy gọi method để chọn hành vi rõ ràng:
    let x: u8 = 250;
    println!("wrapping_add(10)    = {}", x.wrapping_add(10)); // 4
    println!("saturating_add(10)  = {}", x.saturating_add(10)); // 255
    println!("checked_add(10)     = {:?}", x.checked_add(10)); // None (Option, bài 03)
    println!("overflowing_add(10) = {:?}", x.overflowing_add(10)); // (4, true)

    // let boom = x + 10; // ❌ compiler thấy được trước nên báo lỗi ngay lúc compile
}

// ─────────────────────────────────────────────────────────────────────────────
fn compound_types() {
    section("4. Tuple & mảng");

    // Tuple: gom các giá trị KHÁC kiểu, độ dài cố định (như std::tuple / ValueTuple C#).
    let tup: (i32, f64, char) = (500, 6.4, 'z');
    let (a, b, c) = tup; // destructuring, giống Python
    println!("a={a} b={b} c={c}, tup.0={}", tup.0);
    // `()` gọi là "unit", tuple rỗng, vai trò như `void`.

    // Mảng: CÙNG kiểu, độ dài cố định lúc compile, nằm trên stack (như `int arr[5]`).
    // Kiểu viết là [T; N]. Cần mảng co giãn được thì dùng Vec<T> (bài 04).
    let arr: [i32; 5] = [1, 2, 3, 4, 5];
    let zeros = [0u8; 4]; // [0, 0, 0, 0]
    println!("arr = {arr:?}, len = {}, zeros = {zeros:?}", arr.len());
    // `{:?}` là định dạng Debug: in được tuple, mảng, struct... (`{}` thì không)

    // Mảng luôn được kiểm tra biên lúc chạy: truy cập ngoài biên sẽ panic, không phải UB như C.
    let idx = arr.len(); // 5
    // arr[idx] sẽ panic: "index out of bounds: the len is 5 but the index is 5"
    // `.get()` trả về Option thay vì panic (`if let` sẽ học ở bài 03):
    if let Some(v) = arr.get(idx) {
        println!("arr[{idx}] = {v}");
    } else {
        println!("arr.get({idx}) = None (ngoài biên)");
    }
}

// ─────────────────────────────────────────────────────────────────────────────
fn functions_and_expressions() {
    section("5. Hàm & biểu thức");

    println!("add(2, 3) = {}", add(2, 3));
    println!("distance(3, 10) = {}", distance(3, 10));

    // Block `{ ... }` là một BIỂU THỨC: giá trị của nó là biểu thức cuối KHÔNG có `;`.
    let y = {
        let x = 3;
        x * x + 1 // không có `;` nên đây là giá trị của cả block
    };
    println!("y = {y}");

    let (q, r) = div_mod(17, 5);
    println!("17 = 5 * {q} + {r}");
}

// Kiểu tham số BẮT BUỘC phải ghi; kiểu trả về đặt sau `->`.
// Không cần khai báo trước (forward declaration) như C: thứ tự hàm trong file không quan trọng.
// Quy ước đặt tên: snake_case cho hàm và biến.
fn add(a: i32, b: i32) -> i32 {
    a + b // giá trị trả về. Nếu thêm `;` thì thân hàm trả về () và bị lỗi mismatched types
}

fn distance(a: i32, b: i32) -> i32 {
    if a > b {
        return a - b; // vẫn dùng được `return` để thoát sớm
    }
    b - a
}

// Trả nhiều giá trị bằng tuple, không cần out-param kiểu C/C#.
fn div_mod(a: i32, b: i32) -> (i32, i32) {
    (a / b, a % b)
}

// ─────────────────────────────────────────────────────────────────────────────
fn control_flow() {
    section("6. Điều khiển luồng");

    // `if` là biểu thức nên dùng thay toán tử ba ngôi (Rust KHÔNG có `?:`).
    // Không cần ngoặc tròn quanh điều kiện, nhưng ngoặc nhọn là bắt buộc.
    let n = 7;
    let parity = if n % 2 == 0 { "chẵn" } else { "lẻ" }; // hai nhánh phải cùng kiểu
    println!("{n} là số {parity}");

    // `loop`: lặp vô hạn (như while(true)), `break` có thể kèm giá trị trả về.
    let mut counter = 0;
    let result = loop {
        counter += 1; // Rust KHÔNG có ++ / --
        if counter == 10 {
            break counter * 2;
        }
    };
    println!("loop trả về {result}");

    // Nhãn vòng lặp: break/continue thẳng ra vòng ngoài (thay cho goto/cờ hiệu trong C).
    'outer: for i in 0..5 {
        for j in 0..5 {
            if i * j == 6 {
                println!("tìm thấy i={i}, j={j}");
                break 'outer;
            }
        }
    }

    // while
    let mut k = 3;
    while k > 0 {
        print!("{k}... ");
        k -= 1;
    }
    println!("phóng!");

    // `for` chỉ duyệt qua iterator. KHÔNG có `for (int i = 0; i < n; i++)` kiểu C.
    // 0..5 là [0, 5), 0..=5 là [0, 5], giống range() của Python.
    for i in (1..=5).rev() {
        print!("{i} ");
    }
    println!();

    let fruits = ["táo", "cam", "xoài"];
    for (i, f) in fruits.iter().enumerate() {
        // giống enumerate() của Python
        println!("  {i}: {f}");
    }
}
