//! Bài 03 — struct, enum, `match`, `Option` / `Result`.
//!
//! Chạy demo:   cargo run -p struct-enum
//! Làm bài tập: src/exercises.rs, rồi chạy `cargo test -p struct-enum`
//!
//! Như các bài trước, thử bỏ comment các dòng ❌ để xem compiler báo lỗi gì.

mod exercises;

fn main() {
    structs();
    tuple_and_unit_structs();
    methods();
    derive_debug();
    enums();
    pattern_matching();
    option();
    result();
    match_and_ownership();
}

fn section(title: &str) {
    println!("\n=== {title} ===");
}

// ─────────────────────────────────────────────────────────────────────────────
// Định nghĩa struct đặt ngoài hàm (giống C). Không có dấu `;` sau `}`.
// Mặc định mọi field là private đối với module khác; thêm `pub` để công khai (xem exercises.rs).
struct User {
    name: String, // struct SỞ HỮU String này: drop User thì name cũng bị drop
    age: u32,
    active: bool,
}

fn structs() {
    section("1. struct: gom nhiều giá trị có tên");

    // Khởi tạo: phải gán ĐỦ mọi field (không có giá trị mặc định ngầm như C#, không có rác như C).
    let u1 = User {
        name: String::from("An"),
        age: 20,
        active: true,
    };
    println!("{} {} tuổi, active = {}", u1.name, u1.age, u1.active);

    // Tính bất biến áp dụng cho CẢ struct: không có kiểu "chỉ field này mut".
    // u1.age = 21; // ❌ error[E0594]: cannot assign to `u1.age`, as `u1` is not declared as mutable
    let mut u2 = User {
        name: String::from("Bình"),
        age: 30,
        active: false,
    };
    u2.age += 1;
    println!("{} giờ {} tuổi", u2.name, u2.age);

    // Field init shorthand: biến trùng tên field thì viết gọn (giống JS).
    let u3 = make_user(String::from("Chi"), 25);
    println!("{} {} tuổi, active = {}", u3.name, u3.age, u3.active);

    // Struct update syntax: lấy các field còn lại từ một struct khác.
    // CHÚ Ý: đây là MOVE từng field. `name` (String) bị move khỏi u3, nên sau đó
    // u3.name không dùng được nữa, nhưng u3.age (u32, kiểu Copy) thì vẫn dùng được.
    let u4 = User {
        active: false,
        ..u3
    };
    println!("{} {} tuổi, active = {}", u4.name, u4.age, u4.active);
    // println!("{}", u3.name); // ❌ error[E0382]: borrow of moved value: `u3.name`
    println!("u3.age vẫn đọc được: {}", u3.age);
}

fn make_user(name: String, age: u32) -> User {
    User {
        name, // tức là `name: name`
        age,
        active: true,
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Tuple struct: field không có tên, truy cập bằng .0, .1 ...
struct Rgb(u8, u8, u8);

// Newtype: bọc một kiểu có sẵn để compiler phân biệt được hai thứ cùng là f64.
struct Meters(f64);
struct Feet(f64);

// Unit struct: không có field nào. Có ích khi học trait (bài 06).
struct Marker;

fn tuple_and_unit_structs() {
    section("2. Tuple struct, newtype, unit struct");

    let red = Rgb(255, 0, 0);
    println!("red = ({}, {}, {})", red.0, red.1, red.2);

    // Destructuring: tách struct thành các biến, như tuple ở bài 01.
    let Rgb(r, g, b) = red;
    println!("r = {r}, g = {g}, b = {b}");

    let height = Meters(1.75);
    let rope = Feet(10.0);
    println!("cao {} m, dây dài {} ft", height.0, rope.0);
    // print_meters(rope); // ❌ error[E0308]: mismatched types, expected `Meters`, found `Feet`
    print_meters(height);
    // Trong C, `typedef double meters;` chỉ là tên khác, truyền nhầm feet vẫn compile được.
    // Newtype của Rust là kiểu mới thật sự, nhưng không tốn thêm byte nào lúc chạy.

    let _m = Marker;
    println!(
        "size_of::<Marker>() = {} byte",
        std::mem::size_of::<Marker>()
    );
}

fn print_meters(m: Meters) {
    println!("print_meters: {} m", m.0);
}

// ─────────────────────────────────────────────────────────────────────────────
struct Rect {
    w: u32,
    h: u32,
}

// Method viết trong khối `impl`, tách rời khỏi định nghĩa dữ liệu (khác class của C++/C#).
// Một kiểu có thể có nhiều khối impl.
impl Rect {
    // Associated function: không có `self`, gọi bằng `Rect::new(...)`.
    // Giống static method của C++/C#. Rust không có constructor: `new` chỉ là quy ước đặt tên.
    // `Self` là tên khác của kiểu đang impl, ở đây là `Rect`.
    fn new(w: u32, h: u32) -> Self {
        Self { w, h }
    }

    fn square(size: u32) -> Self {
        Self { w: size, h: size }
    }

    // &self: mượn đọc (tương đương `fn area(self: &Rect)`). Như method `const` của C++.
    fn area(&self) -> u32 {
        self.w * self.h // self là tường minh, không ngầm định như `this` trong C++/C#
    }

    // &mut self: mượn để sửa.
    fn double(&mut self) {
        self.w *= 2;
        self.h *= 2;
    }

    // self: lấy quyền sở hữu. Sau khi gọi, biến cũ bị move và không dùng được nữa.
    // Hay dùng cho method "biến đổi thành thứ khác".
    fn into_tuple(self) -> (u32, u32) {
        (self.w, self.h)
    }
}

fn methods() {
    section("3. impl: method và associated function");

    let mut r = Rect::new(3, 4);
    println!("Rect::new(3, 4).area() = {}", r.area());

    // Gọi method tự động mượn: `r.double()` chính là `Rect::double(&mut r)`.
    // Không cần phân biệt `.` và `->` như C++.
    r.double();
    println!("sau double: {}x{}, area = {}", r.w, r.h, Rect::area(&r));

    let sq = Rect::square(5);
    println!("Rect::square(5).area() = {}", sq.area());

    let (w, h) = r.into_tuple();
    println!("into_tuple = ({w}, {h})");
    // println!("{}", r.area()); // ❌ error[E0382]: borrow of moved value: `r`
}

// ─────────────────────────────────────────────────────────────────────────────
// #[derive(...)] bảo compiler tự sinh code cho một số khả năng chuẩn (đều là trait, bài 06):
//   Debug     : in bằng {:?} và {:#?}
//   Clone     : có .clone()
//   Copy      : gán là copy thay vì move (chỉ được nếu MỌI field đều Copy, nên String thì không)
//   PartialEq : so sánh bằng == và !=, và assert_eq! cần nó
#[derive(Debug, Clone, Copy, PartialEq)]
struct Point {
    x: i32,
    y: i32,
}

fn derive_debug() {
    section("4. #[derive]: Debug, Clone, Copy, PartialEq");

    let p = Point { x: 1, y: 2 };
    let q = p; // Copy: p vẫn dùng được
    println!("p = {p:?}");
    println!("q (pretty) = {q:#?}");
    println!("p == q: {}", p == q);

    // Không derive thì không in được, cũng không so sánh được:
    // let r = Rect::new(1, 2);
    // println!("{r:?}");     // ❌ error[E0277]: `Rect` doesn't implement `Debug`
    // r == Rect::new(1, 2);  // ❌ error[E0369]: binary operation `==` cannot be applied to type `Rect`
    // C++ (trước C++20) và C# cũng không tự có ==, nhưng C# có ToString() mặc định.
    // Rust thì cái gì cũng phải xin tường minh, và derive là cách xin ngắn nhất.

    // dbg! in ra file:dòng, biểu thức và giá trị, rồi trả lại giá trị. Rất tiện để debug.
    let sum = dbg!(p.x + q.y);
    println!("sum = {sum}");
}

// ─────────────────────────────────────────────────────────────────────────────
// enum kiểu C: chỉ là danh sách giá trị.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Weekday {
    Mon,
    Tue,
    Wed,
    Thu,
    Fri,
    Sat,
    Sun,
}

// enum mang dữ liệu: MỖI biến thể (variant) có thể chứa dữ liệu khác nhau.
// Trong C phải tự làm bằng `struct { int tag; union { ... } }` và tự nhớ kiểm tra tag.
// C# chỉ mới có thứ tương tự gần đây, Python không có. Đây là một trong những tính năng
// mạnh nhất của Rust, còn gọi là "tagged union" hay "sum type".
#[derive(Debug)]
enum Message {
    Quit,                    // không có dữ liệu
    Move { x: i32, y: i32 }, // giống struct có tên field
    Write(String),           // giống tuple struct
    ChangeColor(u8, u8, u8),
}

// enum cũng có impl như struct.
impl Message {
    fn describe(&self) -> String {
        match self {
            Message::Quit => String::from("thoát"),
            Message::Move { x, y } => format!("di chuyển tới ({x}, {y})"),
            Message::Write(text) => format!("viết {text:?}"),
            Message::ChangeColor(r, g, b) => format!("đổi màu ({r}, {g}, {b})"),
        }
    }
}

fn enums() {
    section("5. enum: kiểu có một trong nhiều dạng");

    let week = [
        Weekday::Mon,
        Weekday::Tue,
        Weekday::Wed,
        Weekday::Thu,
        Weekday::Fri,
        Weekday::Sat,
        Weekday::Sun,
    ];
    for d in week {
        println!("{d:?}: cuối tuần? {}", is_weekend(d));
    }
    // Ép enum kiểu C sang số: như C, bắt đầu từ 0.
    println!("Weekday::Wed as i32 = {}", Weekday::Wed as i32);

    let msgs = [
        Message::Move { x: 3, y: -1 },
        Message::Write(String::from("xin chào")),
        Message::ChangeColor(0, 128, 255),
        Message::Quit,
    ];
    for m in &msgs {
        println!("{m:?} -> {}", m.describe());
    }

    // Kích thước của enum = biến thể lớn nhất + chỗ cho tag (có thể thêm padding).
    println!(
        "size_of::<Message>() = {} byte",
        std::mem::size_of::<Message>()
    );
}

fn is_weekend(d: Weekday) -> bool {
    // matches! là cách viết gọn của match trả về bool.
    matches!(d, Weekday::Sat | Weekday::Sun)
}

// ─────────────────────────────────────────────────────────────────────────────
fn pattern_matching() {
    section("6. match: switch phiên bản mạnh");

    // match phải VÉT CẠN (exhaustive): thiếu trường hợp nào là lỗi compile.
    // Không có fall-through như switch của C, nên không cần `break`.
    for n in [-5, 0, 1, 7, 13, 42, 100] {
        let desc = match n {
            i32::MIN..=-1 => "âm", // khoảng, gồm cả hai đầu
            0 => "không",
            1 | 3 | 5 | 7 | 9 => "lẻ, dưới 10", // nhiều giá trị
            x if x % 2 == 0 && x < 50 => "chẵn, dưới 50", // guard: điều kiện thêm
            10..=50 => "lẻ, từ 10 tới 50",
            _ => "lớn", // _ khớp mọi thứ, như `default:`
        };
        println!("{n:>4}: {desc}");
    }
    // Bỏ nhánh `_` thì: ❌ error[E0004]: non-exhaustive patterns: `i32::MIN..=-1_i32` ... not covered
    // (compiler còn chỉ ra chính xác giá trị nào chưa được xử lý).

    // match trên tuple: kiểm tra nhiều giá trị cùng lúc.
    for (a, b) in [(0, 0), (0, 5), (3, 0), (2, 2)] {
        let s = match (a, b) {
            (0, 0) => String::from("gốc toạ độ"),
            (0, y) => format!("trên trục y, y = {y}"),
            (x, 0) => format!("trên trục x, x = {x}"),
            (x, y) if x == y => String::from("trên đường chéo"),
            _ => String::from("chỗ khác"),
        };
        println!("({a}, {b}): {s}");
    }

    // Destructuring struct trong match. `..` bỏ qua các field còn lại.
    let p = Point { x: 0, y: 7 };
    match p {
        Point { x: 0, y } => println!("{p:?} nằm trên trục y, y = {y}"),
        Point { x, .. } => println!("{p:?} có x = {x}"),
    }

    // Thêm một biến thể vào enum Weekday thì mọi match thiếu biến thể đó đều báo lỗi.
    // Đây là lý do nên hạn chế dùng `_` khi match enum của chính mình: để compiler nhắc bạn.
    let d = Weekday::Tue;
    let kind = match d {
        Weekday::Mon | Weekday::Tue | Weekday::Wed | Weekday::Thu | Weekday::Fri => "ngày làm",
        Weekday::Sat | Weekday::Sun => "ngày nghỉ",
    };
    println!("{d:?} là {kind}");
}

// ─────────────────────────────────────────────────────────────────────────────
fn option() {
    section("7. Option<T>: thay cho null");

    // Rust không có null. "Có thể không có giá trị" được ghi thẳng vào kiểu:
    //   enum Option<T> { None, Some(T) }   (có sẵn, không cần viết `Option::`)
    // Giống std::optional<T> (C++), T? (C#), Optional[T] (Python), nhưng compiler BẮT BUỘC
    // bạn xử lý trường hợp None trước khi lấy được giá trị bên trong.
    let a: Option<u32> = find_age("An");
    let b: Option<u32> = find_age("Dũng");
    // let c = a + 1; // ❌ error[E0369]: cannot add `{integer}` to `Option<u32>`

    // Cách 1: match.
    for x in [a, b] {
        match x {
            Some(v) => println!("có giá trị {v}"),
            None => println!("không có gì"),
        }
    }

    // Cách 2: if let, khi chỉ quan tâm một trường hợp.
    if let Some(v) = a {
        println!("if let: a chứa {v}");
    }

    // Cách 3: let ... else: lấy giá trị ra, không có thì phải thoát (return/break/continue/panic).
    // Tránh được việc code lồng sâu. Xem hàm first_even bên dưới.
    println!(
        "first_even(&[1, 3, 4, 6]) = {:?}",
        first_even(&[1, 3, 4, 6])
    );
    println!("first_even(&[1, 3]) = {:?}", first_even(&[1, 3]));
    println!(
        "describe_first_even(&[7, 8]) = {}",
        describe_first_even(&[7, 8])
    );
    println!("describe_first_even(&[7]) = {}", describe_first_even(&[7]));

    // Một vài method hay dùng:
    println!(
        "a.is_some() = {}, b.is_none() = {}",
        a.is_some(),
        b.is_none()
    );
    println!("b.unwrap_or(0) = {}", b.unwrap_or(0)); // giống `b ?? 0` của C#
    println!("a.unwrap() = {}", a.unwrap()); // lấy ra, nếu là None thì PANIC
    // b.unwrap();          // panic: called `Option::unwrap()` on a `None` value
    // b.expect("cần số");  // panic với thông báo của bạn
    // unwrap/expect chỉ nên dùng khi chắc chắn có giá trị, hoặc trong test và code thử nghiệm.

    // Nhiều hàm thư viện chuẩn trả về Option thay vì panic hoặc trả giá trị đặc biệt:
    let n: i32 = 2_000_000_000;
    println!("n.checked_add(n) = {:?}", n.checked_add(n)); // tràn số thì None
    println!("\"chào\".chars().next() = {:?}", "chào".chars().next());
    println!("\"\".chars().next() = {:?}", "".chars().next());
    println!("\"a=1\".split_once('=') = {:?}", "a=1".split_once('='));
}

// Tra tuổi theo tên. match được cả trên &str.
fn find_age(name: &str) -> Option<u32> {
    match name {
        "An" => Some(20),
        "Bình" => Some(31),
        _ => None,
    }
}

// Trả về chỉ số của số chẵn đầu tiên, hoặc None. Không còn kiểu "trả -1 nếu không thấy" của C.
fn first_even(xs: &[i32]) -> Option<usize> {
    for (i, &x) in xs.iter().enumerate() {
        if x % 2 == 0 {
            return Some(i);
        }
    }
    None
}

fn describe_first_even(xs: &[i32]) -> String {
    let Some(i) = first_even(xs) else {
        return String::from("không có số chẵn");
    };
    // Từ đây i là usize bình thường.
    format!("số chẵn đầu tiên là {} ở vị trí {i}", xs[i])
}

// ─────────────────────────────────────────────────────────────────────────────
// Kiểu lỗi tự định nghĩa: một enum liệt kê mọi cách có thể hỏng.
#[derive(Debug, PartialEq)]
enum TempError {
    Empty,
    NotANumber,
    BelowAbsoluteZero(i32), // mang theo giá trị gây lỗi
}

fn result() {
    section("8. Result<T, E>: thay cho exception");

    // Rust không có exception. Hàm có thể thất bại trả về:
    //   enum Result<T, E> { Ok(T), Err(E) }
    // Lỗi là một GIÁ TRỊ bình thường, nằm ngay trong chữ ký hàm, không thể quên bắt.
    // (Khác try/catch của C++/C#/Python: nhìn chữ ký không biết hàm có ném hay không.)
    // (Gần với cách trả mã lỗi của C, nhưng không thể vô tình bỏ qua và dùng kết quả rác.)

    // str::parse trả về Result. `::<i32>` ("turbofish") chỉ định kiểu muốn parse ra.
    for s in ["42", "-7", "abc", "99999999999"] {
        match s.parse::<i32>() {
            Ok(n) => println!("{s:?} -> Ok({n})"),
            Err(e) => println!("{s:?} -> Err: {e}"),
        }
    }

    for s in ["25", "  -300 ", "", "nóng"] {
        println!("parse_celsius({s:?}) = {:?}", parse_celsius(s));
    }

    // Kết quả trả về nên được dùng. Bỏ qua một Result là compiler cảnh báo:
    // parse_celsius("1"); // ⚠️ warning: unused `Result` that must be used

    // Cũng có unwrap / expect / unwrap_or / is_ok / is_err giống Option.
    println!(
        "parse_celsius(\"x\").unwrap_or(0) = {}",
        parse_celsius("x").unwrap_or(0)
    );

    // Option và Result chuyển qua lại được (tự viết bằng match cũng được):
    let maybe: Option<i32> = parse_celsius("10").ok(); // Result -> Option (bỏ thông tin lỗi)
    println!("parse_celsius(\"10\").ok() = {maybe:?}");

    // Viết match cho từng lỗi rất dài dòng. Bài 05 sẽ học toán tử `?` để làm gọn việc này.
    // Ở bài này hãy viết match đầy đủ để hiểu `?` làm gì bên dưới.
}

fn parse_celsius(s: &str) -> Result<i32, TempError> {
    let s = s.trim(); // bỏ khoảng trắng hai đầu, trả về &str (slice của s gốc)
    if s.is_empty() {
        return Err(TempError::Empty);
    }
    let n = match s.parse::<i32>() {
        Ok(n) => n,
        Err(_) => return Err(TempError::NotANumber), // `_`: bỏ qua lỗi gốc
    };
    if n < -273 {
        return Err(TempError::BelowAbsoluteZero(n));
    }
    Ok(n)
}

// ─────────────────────────────────────────────────────────────────────────────
fn match_and_ownership() {
    section("9. match và ownership");

    // match trên một THAM CHIẾU thì các biến bắt được cũng là tham chiếu
    // (default binding mode). Đây là lý do describe(&self) ở trên chạy được mà không move.
    // (if let cũng là pattern matching nên cùng quy tắc với match.)
    let msg = Message::Write(String::from("hello"));
    if let Message::Write(text) = &msg {
        println!("text có kiểu &String: {text}");
    }
    println!("msg vẫn dùng được: {msg:?}");

    // match trên GIÁ TRỊ thì String bên trong bị move ra.
    if let Message::Write(text) = msg {
        println!("text có kiểu String, đã lấy quyền sở hữu: {text}");
    }
    // println!("{msg:?}"); // ❌ error[E0382]: borrow of moved value: `msg`

    // Muốn sửa dữ liệu bên trong enum thì match trên &mut.
    let mut opt = Some(10);
    if let Some(v) = &mut opt {
        *v += 5; // v có kiểu &mut i32
    }
    println!("opt sau khi sửa: {opt:?}");

    // Option<&T>: mượn giá trị bên trong một Option mà không lấy nó ra.
    let name: Option<String> = Some(String::from("An"));
    let borrowed: Option<&String> = name.as_ref();
    println!("borrowed = {borrowed:?}, name vẫn còn: {name:?}");

    // Mẹo: Option<&T> và Option<Box<T>> có cùng kích thước với con trỏ thường,
    // vì None được biểu diễn bằng giá trị 0 mà tham chiếu hợp lệ không bao giờ có.
    // Tức là "nullable pointer" của C, nhưng an toàn.
    println!(
        "size_of::<&i32>() = {}, size_of::<Option<&i32>>() = {}",
        std::mem::size_of::<&i32>(),
        std::mem::size_of::<Option<&i32>>()
    );
}
