//! Bài 02 — Ownership, borrowing, slice.
//!
//! Chạy demo:   cargo run -p ownership
//! Làm bài tập: src/exercises.rs, rồi chạy `cargo test -p ownership`
//!
//! Đây là bài quan trọng nhất khi học Rust: mọi bài sau đều dựa trên nó.
//! Như bài 01, thử bỏ comment các dòng ❌ để xem compiler báo lỗi gì.
//! Ở bài này, đọc lỗi của borrow checker chính là một nửa nội dung bài học.

mod exercises;

fn main() {
    scope_and_heap();
    move_semantics();
    copy_and_clone();
    ownership_and_functions();
    references();
    mutable_references();
    dangling_references();
    slices();
    string_slices();
}

fn section(title: &str) {
    println!("\n=== {title} ===");
}

// ─────────────────────────────────────────────────────────────────────────────
fn scope_and_heap() {
    section("1. Ba quy tắc ownership, stack và heap");

    // Ba quy tắc:
    //   1. Mỗi giá trị có một chủ sở hữu (owner), là một biến.
    //   2. Tại một thời điểm chỉ có ĐÚNG MỘT owner.
    //   3. Khi owner ra khỏi scope, giá trị bị huỷ (drop) và bộ nhớ của nó được giải phóng.
    //
    // Quy tắc 3 chính là RAII của C++ (destructor chạy ở cuối scope), nhưng áp dụng cho
    // MỌI kiểu mà không cần smart pointer. Không có garbage collector như C#/Python,
    // cũng không phải tự gọi free/delete như C.

    {
        // i32 nằm hoàn toàn trên stack.
        let n = 42;
        // String gồm 3 phần trên stack (con trỏ, len, capacity),
        // còn nội dung "xin chào" nằm trên heap.
        let s = String::from("xin chào");
        println!("n = {n}, s = {s}, s.len() = {} byte", s.len());
    } // <- s ra khỏi scope: Rust tự drop s và giải phóng vùng heap. Không leak, không double free.
    // println!("{s}"); // ❌ error[E0425]: cannot find value `s` in this scope

    // String là chuỗi trên heap, thay đổi được (như std::string / StringBuilder).
    // Bài 04 sẽ học kỹ, ở bài này nó là ví dụ tiêu biểu cho kiểu "sở hữu vùng nhớ heap".
    let mut s = String::from("hello");
    s.push_str(", world"); // nối chuỗi, có thể phải cấp phát lại vùng heap lớn hơn
    s.push('!'); // nối một ký tự
    // format! giống println! nhưng trả về một String mới thay vì in ra.
    let msg = format!("{s} ({} byte)", s.len());
    println!("{msg}");
}

// ─────────────────────────────────────────────────────────────────────────────
fn move_semantics() {
    section("2. Move: phép gán chuyển quyền sở hữu");

    let s1 = String::from("hello");
    let s2 = s1; // MOVE: chỉ copy con trỏ/len/capacity, và s1 không còn dùng được nữa
    // println!("{s1}"); // ❌ error[E0382]: borrow of moved value: `s1`
    println!("s2 = {s2}");

    // Vì sao? Nếu s1 và s2 cùng trỏ tới một vùng heap thì khi cả hai ra khỏi scope,
    // vùng đó bị giải phóng HAI lần (double free). Rust chặn điều này lúc compile
    // bằng cách coi s1 đã mất quyền sở hữu.
    //
    // So với C++: `auto s2 = s1;` là copy sâu. Muốn move phải viết `std::move(s1)`, và sau đó
    // s1 vẫn dùng được ở trạng thái "valid but unspecified", một nguồn bug quen thuộc.
    // Rust làm ngược lại: move là MẶC ĐỊNH, và compiler cấm dùng s1 sau khi đã move.
    //
    // So với C#/Python: `s2 = s1` làm hai biến cùng trỏ tới một đối tượng, GC lo việc giải phóng.
    // Rust không có GC nên phải biết chính xác ai giải phóng: owner duy nhất.

    // Biến đã bị move vẫn gán lại được: nó nhận một giá trị mới và lại là owner.
    let mut a = String::from("một");
    let b = a;
    a = String::from("hai");
    println!("a = {a}, b = {b}");
}

// ─────────────────────────────────────────────────────────────────────────────
fn copy_and_clone() {
    section("3. Copy và clone");

    // Kiểu nhỏ, nằm hoàn toàn trên stack thì là `Copy`: gán là copy bit, biến cũ vẫn dùng được.
    // Gồm: số nguyên, số thực, bool, char, và tuple/mảng chỉ chứa các kiểu Copy.
    let x = 5;
    let y = x; // copy, không phải move
    println!("x = {x}, y = {y}");

    let arr = [1, 2, 3];
    let arr2 = arr; // [i32; 3] cũng là Copy
    println!("arr = {arr:?}, arr2 = {arr2:?}");

    // String KHÔNG phải Copy vì nó sở hữu vùng nhớ heap. Muốn copy sâu thì phải gọi .clone()
    // một cách tường minh. Nhìn thấy .clone() là biết ở đây có cấp phát + copy, có thể tốn kém.
    let s1 = String::from("hello");
    let s2 = s1.clone();
    println!("s1 = {s1}, s2 = {s2}");

    // Tuple chứa một String thì cũng không phải Copy, gán là move cả tuple.
    let pair = (1, String::from("a"));
    let pair2 = pair;
    // println!("{:?}", pair); // ❌ error[E0382]: borrow of moved value: `pair`
    println!("pair2 = {pair2:?}");
}

// ─────────────────────────────────────────────────────────────────────────────
fn ownership_and_functions() {
    section("4. Ownership khi gọi hàm");

    // Truyền tham số giống hệt phép gán: String bị move, i32 được copy.
    let s = String::from("sách");
    takes_ownership(s);
    // println!("{s}"); // ❌ error[E0382]: borrow of moved value: `s`

    let n = 5;
    makes_copy(n);
    println!("n vẫn dùng được: {n}");

    // Hàm trả quyền sở hữu ra ngoài qua giá trị trả về.
    let s = gives_ownership();
    let s = takes_and_gives_back(s);
    println!("nhận lại: {s}");

    // Cứ phải đưa vào rồi trả ra thế này thì rất phiền. Giải pháp: MƯỢN (borrow), phần 5.
}

fn takes_ownership(s: String) {
    println!("  takes_ownership nhận: {s}");
} // <- s ra khỏi scope và bị drop ở đây: vùng heap được giải phóng ngay khi hàm kết thúc

fn makes_copy(n: i32) {
    println!("  makes_copy nhận: {n}");
}

fn gives_ownership() -> String {
    String::from("quà") // move ra ngoài cho người gọi
}

// `mut s`: owner được quyền sửa giá trị nó sở hữu, như đã thấy ở bài 01.
fn takes_and_gives_back(mut s: String) -> String {
    s.push_str(" (đã sửa)");
    s
}

// ─────────────────────────────────────────────────────────────────────────────
fn references() {
    section("5. Tham chiếu &T: mượn để đọc");

    let s = String::from("hello");
    let len = calculate_length(&s); // &s tạo một tham chiếu tới s, s vẫn là owner
    println!("độ dài của {s:?} là {len}"); // s vẫn dùng được

    // Tham chiếu giống con trỏ C ở chỗ nó là một địa chỉ, nhưng:
    //   - luôn trỏ tới dữ liệu hợp lệ: không có null, không có con trỏ treo
    //   - mặc định chỉ được ĐỌC (như `const T*` / `const T&`)
    //   - compiler đảm bảo nó không sống lâu hơn dữ liệu nó trỏ tới
    // Gọi method thì tự dereference: viết r.len(), không cần (*r).len() hay r->len().

    // Nhiều tham chiếu đọc cùng lúc: thoải mái.
    let r1 = &s;
    let r2 = &s;
    println!("r1 = {r1}, r2 = {r2}");

    // Lấy giá trị bên trong thì dùng `*` như C.
    let x = 10;
    let rx = &x;
    println!("*rx * 2 = {}", *rx * 2);
    // Phép toán số học tự xử lý được &i32 (`rx * 2` cũng chạy), nhưng so sánh thì không:
    // if rx > 5 {} // ❌ error[E0308]: mismatched types (expected `&_`, found integer)
    if *rx > 5 {
        println!("*rx > 5");
    }
}

// Quy ước thật sự là nhận `&str` thay vì `&String` (xem phần 9), và clippy sẽ nhắc điều đó.
// Ở đây dùng &String để ví dụ cho đơn giản, nên tắt cảnh báo này.
#[allow(clippy::ptr_arg)]
fn calculate_length(s: &String) -> usize {
    s.len()
} // s ra khỏi scope, nhưng s chỉ là tham chiếu (không phải owner) nên không drop gì cả

// ─────────────────────────────────────────────────────────────────────────────
fn mutable_references() {
    section("6. Tham chiếu khả biến &mut T: mượn để sửa");

    let mut s = String::from("hello");
    change(&mut s); // cả biến lẫn tham chiếu đều phải ghi rõ `mut`
    println!("sau change: {s}");

    // QUY TẮC VÀNG của borrow checker. Tại một thời điểm, chỉ được có MỘT trong hai:
    //   - bao nhiêu tham chiếu đọc &T cũng được, HOẶC
    //   - đúng MỘT tham chiếu ghi &mut T
    // Giống read-write lock ("nhiều người đọc XOR một người ghi"), nhưng kiểm tra lúc
    // COMPILE nên không tốn gì lúc chạy. Quy tắc này loại bỏ data race, và cả lỗi
    // "sửa container trong khi đang duyệt" (iterator invalidation) của C++.

    let r1 = &mut s;
    // let r2 = &mut s; // ❌ error[E0499]: cannot borrow `s` as mutable more than once at a time
    r1.push('!');

    let r3 = &s;
    // let r4 = &mut s; // ❌ error[E0502]: cannot borrow `s` as mutable because it is also borrowed as immutable
    println!("r3 = {r3}");

    // "Tại một thời điểm" được tính tới lần DÙNG CUỐI của tham chiếu, không phải cuối scope
    // (gọi là NLL, non-lexical lifetimes). r1 và r3 không còn được dùng sau các dòng trên,
    // nên bây giờ mượn &mut lại được:
    let r5 = &mut s;
    r5.push_str(" again");
    println!("r5 = {r5}");

    // Tham chiếu tới số: phải `*` để gán, giống con trỏ trong C.
    let mut count = 0;
    let rc = &mut count;
    *rc += 1; // tương đương `*p += 1;` trong C
    println!("count = {count}");
}

fn change(s: &mut String) {
    s.push_str(", world");
}

// ─────────────────────────────────────────────────────────────────────────────
fn dangling_references() {
    section("7. Không có con trỏ treo (dangling)");

    // Trong C, trả về địa chỉ của biến cục bộ là bug kinh điển:
    //     char* dangle() { char s[] = "hi"; return s; }   // s đã chết khi hàm trả về
    // Rust từ chối compile phiên bản tương tự (hàm `dangle` đang comment ở dưới).
    // Cách sửa: trả về chính String, tức là chuyển quyền sở hữu ra ngoài.
    let s = no_dangle();
    println!("no_dangle() = {s}");

    // Tương tự, tham chiếu không được sống lâu hơn biến nó trỏ tới:
    // let r;
    // {
    //     let x = 5;
    //     r = &x; // ❌ error[E0597]: `x` does not live long enough
    // }
    // println!("{r}");
}

// ❌ error[E0106]: missing lifetime specifier
//    Compiler giải thích: kiểu trả về chứa một giá trị mượn, nhưng không có tham số nào để mượn từ đó.
// fn dangle() -> &String {
//     let s = String::from("hello");
//     &s
// }

fn no_dangle() -> String {
    String::from("hello")
}

// ─────────────────────────────────────────────────────────────────────────────
fn slices() {
    section("8. Slice &[T]: mượn một đoạn của mảng");

    // Slice là tham chiếu tới một đoạn liên tiếp, gồm con trỏ + độ dài ("fat pointer").
    // Giống std::span (C++20) / Span<T> (C#), nhưng được borrow checker bảo vệ.
    // Range giống bài 01: [a..b] là [a, b), được bỏ trống một hoặc cả hai đầu.
    let arr = [10, 20, 30, 40, 50];
    let mid: &[i32] = &arr[1..4]; // [20, 30, 40]
    let head = &arr[..2]; // [10, 20]
    let tail = &arr[3..]; // [40, 50]
    println!("mid = {mid:?}, head = {head:?}, tail = {tail:?}");
    // &arr[2..9] sẽ panic: "range end index 9 out of range for slice of length 5"

    // Hàm nhận &[i32] dùng được với mảng mọi độ dài (và với Vec ở bài 04),
    // linh hoạt hơn kiểu [i32; 5] cố định trong bài max_of của bài 01.
    println!("sum(&arr) = {}, sum(mid) = {}", sum(&arr), sum(mid));

    // Slice khả biến &mut [T] sửa trực tiếp dữ liệu gốc.
    let mut nums = [1, 2, 3, 4, 5, 6];
    zero_out(&mut nums[2..4]);
    println!("nums sau zero_out(&mut nums[2..4]) = {nums:?}");
}

// Duyệt slice đọc: phần tử là &i32, dùng pattern `&x` để lấy ra i32 (xem bài 01).
fn sum(xs: &[i32]) -> i32 {
    let mut total = 0;
    for &x in xs {
        total += x;
    }
    total
}

// Duyệt slice khả biến: phần tử là &mut i32, gán qua `*x`.
// Cách khác: `for i in 0..xs.len() { xs[i] = 0; }`, nhưng clippy sẽ gợi ý cách dưới.
fn zero_out(xs: &mut [i32]) {
    for x in xs {
        *x = 0;
    }
}

// ─────────────────────────────────────────────────────────────────────────────
fn string_slices() {
    section("9. &str: slice của chuỗi");

    // &str là slice của một chuỗi UTF-8. Literal "..." có kiểu &str (chính xác là
    // &'static str: trỏ vào dữ liệu nằm sẵn trong file thực thi, sống suốt chương trình).
    let s = String::from("hello world");
    let hello: &str = &s[0..5];
    let world = &s[6..];
    println!("hello = {hello:?}, world = {world:?}");

    // CHÚ Ý: chỉ số của &str là chỉ số BYTE, không phải chỉ số ký tự.
    // 'à' chiếm 2 byte trong UTF-8, nên "chào" dài 5 byte. Cắt giữa một ký tự sẽ panic.
    let vn = String::from("chào");
    println!(
        "{vn:?}.len() = {} byte, &vn[0..2] = {:?}",
        vn.len(),
        &vn[0..2]
    );
    // &vn[0..3] sẽ panic: "byte index 3 is not a char boundary"
    // Duyệt theo ký tự thì dùng .chars():
    for c in vn.chars() {
        print!("[{c}] ");
    }
    println!();

    // Slice giữ cho dữ liệu gốc không bị sửa trong lúc đang được mượn:
    let mut text = String::from("xin chào bạn");
    let word = first_word(&text); // word mượn một phần của text
    // text.clear(); // ❌ error[E0502]: cannot borrow `text` as mutable because it is also borrowed as immutable
    println!("first_word = {word:?}");
    text.clear(); // được: word không còn được dùng nữa
    println!("text sau clear = {text:?}");
    // Trong C, giữ một con trỏ vào giữa buffer rồi realloc/free buffer đó thì con trỏ cũ
    // thành con trỏ treo mà compiler không hề báo. Rust bắt được lỗi này lúc compile.

    // Quy ước: tham số chuỗi chỉ để đọc thì dùng &str thay vì &String, vì &str nhận được
    // cả String (`&text` tự chuyển thành &str) lẫn literal.
    println!("first_word(literal) = {:?}", first_word("một hai ba"));
}

// Kiểu trả về &str mượn từ tham số s, nên kết quả không thể sống lâu hơn chuỗi gốc.
fn first_word(s: &str) -> &str {
    let bytes = s.as_bytes(); // &[u8]: nhìn chuỗi như một mảng byte
    for (i, &b) in bytes.iter().enumerate() {
        if b == b' ' {
            // b' ' là byte của dấu cách (u8), giống ' ' trong C
            return &s[..i];
        }
    }
    s // không có dấu cách: cả chuỗi là một từ
}
