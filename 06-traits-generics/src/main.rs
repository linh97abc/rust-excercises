//! Bài 06 — Trait, generic, lifetime.
//!
//! Chạy demo:   cargo run -p traits-generics
//! Làm bài tập: src/exercises.rs, rồi chạy `cargo test -p traits-generics`
//!
//! Như các bài trước, thử bỏ comment các dòng ❌ để xem compiler báo lỗi gì.
//!
//! Ba chủ đề trong bài đều là cách mô tả cho compiler:
//!   - trait:    "kiểu này làm được những việc gì"
//!   - generic:  "hàm / struct này chạy với những kiểu nào"
//!   - lifetime: "tham chiếu này còn hợp lệ trong bao lâu"
//!
//! Compiler kiểm tra tất cả lúc biên dịch. Lúc chạy không tốn thêm chi phí nào.

mod exercises;

use std::cmp::Ordering;
use std::collections::HashMap;
use std::fmt;
use std::ops::{Add, Mul};
use std::str::FromStr;

fn main() {
    trait_basics();
    default_methods();
    traits_as_parameters();
    generic_functions();
    generic_types();
    derive_std_traits();
    custom_ordering();
    operator_overloading();
    associated_items();
    trait_objects();
    orphan_rule();
    lifetimes();
    lifetimes_in_structs();
}

fn section(title: &str) {
    println!("\n=== {title} ===");
}

// ─────────────────────────────────────────────────────────────────────────────
// Trait: một tập method mà một kiểu cam kết sẽ có.
//
//   C#:      interface INotifier { string Send(string msg); }
//   C++:     struct Notifier { virtual std::string send(...) = 0; };   (lớp trừu tượng)
//   Python:  class Notifier(Protocol):  def send(self, msg: str) -> str: ...
//   Rust:    trait Notifier { fn send(&self, msg: &str) -> String; }
trait Notifier {
    fn channel(&self) -> String;
    fn send(&self, msg: &str) -> String;

    // Method MẶC ĐỊNH (phần 2): có sẵn thân hàm, và được gọi các method khác của trait.
    fn send_all(&self, msgs: &[&str]) -> Vec<String> {
        let mut out = Vec::new();
        for m in msgs {
            out.push(self.send(m));
        }
        out
    }
}

#[derive(Debug)]
struct Email {
    address: String,
}

#[derive(Debug)]
struct Sms {
    phone: String,
}

fn email() -> Email {
    Email {
        address: String::from("an@example.vn"),
    }
}

fn sms() -> Sms {
    Sms {
        phone: String::from("0901234567"),
    }
}

// Khác C# (`class Email : INotifier { ... }`): dữ liệu (struct) và hành vi (impl) tách riêng.
// Một kiểu implement bao nhiêu trait cũng được, mỗi trait một khối `impl Trait for Kiểu`.
impl Notifier for Email {
    fn channel(&self) -> String {
        String::from("email")
    }

    fn send(&self, msg: &str) -> String {
        format!("gửi thư tới {}: {msg}", self.address)
    }
}

impl Notifier for Sms {
    fn channel(&self) -> String {
        String::from("sms")
    }

    fn send(&self, msg: &str) -> String {
        format!("nhắn tới {}: {msg}", self.phone)
    }

    // Ghi đè (override) method mặc định: SMS tính tiền theo tin, nên gộp hết thành một tin.
    fn send_all(&self, msgs: &[&str]) -> Vec<String> {
        vec![self.send(&msgs.join(" | "))]
    }
}

// Trait implement được cho cả kiểu có sẵn như i32, String (giống extension method của C#).
trait Parity {
    fn is_even_number(&self) -> bool;
}

impl Parity for i32 {
    fn is_even_number(&self) -> bool {
        self % 2 == 0
    }
}

fn trait_basics() {
    section("1. Trait: định nghĩa và implement");

    let e = email();
    let s = sms();
    println!("{} -> {}", e.channel(), e.send("xin chào"));
    println!("{} -> {}", s.channel(), s.send("xin chào"));

    println!("4.is_even_number() = {}", 4.is_even_number()); // literal `4` mặc định là i32
    // println!("{}", 4_u8.is_even_number());
    // ❌ E0599: no method named `is_even_number` found for type `u8` (chỉ có impl cho i32)

    // Method của trait chỉ gọi được khi trait đó nằm trong scope. Trait ở module hoặc crate khác
    // thì phải `use` trước, ví dụ phải có `use std::fmt::Write;` mới `write!` được vào một String.
    // Thiếu thì compiler báo E0599 và gợi ý luôn dòng `use` cần thêm.
}

// ─────────────────────────────────────────────────────────────────────────────
fn default_methods() {
    section("2. Method mặc định và ghi đè");

    let msgs = ["họp lúc 9h", "mang laptop"];
    println!("Email: {:?}", email().send_all(&msgs)); // bản mặc định: hai thư
    println!("Sms:   {:?}", sms().send_all(&msgs)); // bản ghi đè: một tin

    // Method mặc định giống hàm virtual có thân trong lớp cơ sở của C++. Nhưng trait KHÔNG có field,
    // không có constructor, và Rust không có kế thừa class. Muốn dùng chung dữ liệu thì cho struct
    // chứa struct (composition).
    //
    // Trait có thể đòi một trait khác (supertrait):
    //     trait Pretty: fmt::Display { ... }
    // nghĩa là "muốn impl Pretty thì kiểu đó phải có Display trước", và trong thân method mặc định
    // của Pretty được dùng `{self}`.
}

// ─────────────────────────────────────────────────────────────────────────────
// Ba cách viết cùng một ý "nhận bất kỳ kiểu nào implement Notifier":

fn announce(n: &impl Notifier, msg: &str) {
    // `impl Trait`: gọn, hợp với trường hợp đơn giản
    println!("  [{}] {}", n.channel(), n.send(msg));
}

fn announce_generic<T: Notifier>(n: &T, msg: &str) {
    // trait bound: dạng đầy đủ, `impl Trait` ở trên chỉ là cách viết tắt của dạng này
    println!("  [{}] {}", n.channel(), n.send(msg));
}

fn announce_debug<T>(n: &T, msg: &str)
where
    T: Notifier + fmt::Debug, // `where` dễ đọc khi bound dài. Nhiều bound nối bằng `+`.
{
    println!("  [{}] {}   (debug: {n:?})", n.channel(), n.send(msg));
}

// `impl Trait` ở kiểu trả về: "trả về một kiểu nào đó có implement Notifier".
// Người gọi chỉ được dùng các method của Notifier, không biết đó là Email.
fn default_notifier() -> impl Notifier {
    Email {
        address: String::from("admin@example.vn"),
    }
}
// Nhưng chỉ được trả về MỘT kiểu cụ thể. Hàm sau không biên dịch:
//
//   fn pick(urgent: bool) -> impl Notifier {
//       if urgent { sms() } else { email() }   // ❌ E0308: `if` and `else` have incompatible types
//   }
//
// Muốn chọn kiểu khác nhau lúc chạy thì dùng trait object (phần 10).

fn traits_as_parameters() {
    section("3. Trait làm tham số: impl Trait, <T: Trait>, where");

    let e = email();
    announce(&e, "cách 1");
    announce_generic(&sms(), "cách 2");
    announce_debug(&e, "cách 3");
    announce(&default_notifier(), "từ default_notifier()");

    // announce(&42, "số");
    // ❌ E0277: the trait bound `{integer}: Notifier` is not satisfied
    // Lỗi báo NGAY TẠI CHỖ GỌI, nói rõ thiếu trait nào.

    // Khác nhau tinh tế: `fn f(a: &impl X, b: &impl X)` cho phép a, b là HAI kiểu khác nhau.
    // `fn f<T: X>(a: &T, b: &T)` bắt a, b cùng một kiểu T.
}

// ─────────────────────────────────────────────────────────────────────────────
// Generic: viết một lần, chạy với nhiều kiểu. `T: PartialOrd` nghĩa là "T so sánh được bằng < >".
fn largest<T: PartialOrd>(items: &[T]) -> &T {
    let mut best = &items[0]; // panic nếu slice rỗng. Đây chỉ là demo, bài tập 3 trả về Option.
    for item in items {
        if item > best {
            best = item;
        }
    }
    best
}

// Thiếu bound thì thân hàm không được dùng `>`:
//
//   fn largest_bad<T>(items: &[T]) -> &T {
//       ...
//       if item > best { ... }   // ❌ E0369: binary operation `>` cannot be applied to type `&T`
//   }                            //    help: consider restricting type parameter `T` with `PartialOrd`

fn print_all<T: fmt::Debug>(label: &str, items: &[T]) {
    println!("  {label}: {items:?}");
}

fn generic_functions() {
    section("4. Hàm generic");

    println!("largest(&[3, 9, 2]) = {}", largest(&[3, 9, 2]));
    println!("largest(&['x', 'b']) = {}", largest(&['x', 'b']));
    println!("largest(&[1.5, -2.0]) = {}", largest(&[1.5, -2.0]));
    println!(
        "largest(&[\"táo\", \"chuối\"]) = {}",
        largest(&["táo", "chuối"])
    );
    // Chỉ định T bằng tay (turbofish `::<>`), giống `"5".parse::<i32>()` mà bạn vẫn dùng:
    println!("largest::<u8>(&[7, 200]) = {}", largest::<u8>(&[7, 200]));
    print_all("Vec<&str>", &["a", "b"]);

    // So sánh với các ngôn ngữ bạn đã biết:
    //
    //   C++ template:  thân template chỉ bị kiểm tra khi instantiate với một kiểu cụ thể. Gọi với
    //                  kiểu không có `>` thì lỗi văng ra từ sâu bên trong template, rất dài.
    //   C# generic:    `where T : IComparable<T>`, rất giống Rust: phải khai báo ràng buộc trước.
    //   Python:        duck typing, sai kiểu thì đến lúc chạy mới biết.
    //   Rust:          thân hàm chỉ được dùng những gì bound cho phép (kiểm tra ngay lúc định nghĩa),
    //                  và nơi gọi phải đưa vào kiểu thoả bound (kiểm tra lúc gọi).
    //
    // Cách biên dịch giống C++ (monomorphization): compiler sinh một bản `largest` riêng cho i32,
    // một bản cho char, v.v. Chạy nhanh như viết tay, đổi lại file nhị phân lớn hơn một chút.
}

// ─────────────────────────────────────────────────────────────────────────────
// Struct generic.
#[derive(Debug)]
struct Pair<T> {
    first: T,
    second: T,
}

// `impl<T>`: khai báo tham số kiểu T trước, rồi mới dùng nó trong `Pair<T>`.
impl<T> Pair<T> {
    fn new(first: T, second: T) -> Self {
        Pair { first, second }
    }

    fn swap(self) -> Pair<T> {
        Pair {
            first: self.second,
            second: self.first,
        }
    }
}

// Khối impl có bound: method `larger` chỉ tồn tại khi T so sánh được.
// Pair<Email> vẫn tạo được, nhưng không gọi được `.larger()`.
impl<T: PartialOrd> Pair<T> {
    fn larger(&self) -> &T {
        if self.first >= self.second {
            &self.first
        } else {
            &self.second
        }
    }
}

// Khối impl cho đúng MỘT kiểu cụ thể: chỉ Pair<f64> mới có `mean`.
impl Pair<f64> {
    fn mean(&self) -> f64 {
        (self.first + self.second) / 2.0
    }
}

// Nhiều tham số kiểu.
#[derive(Debug)]
struct Labeled<L, V> {
    label: L,
    value: V,
}

fn generic_types() {
    section("5. Struct và enum generic");

    let p = Pair::new(3, 8); // T = i32, suy ra từ đối số
    println!("{p:?}, larger = {}", p.larger());
    println!("swap: {:?}", p.swap());

    let f = Pair::new(2.0, 5.0);
    println!("Pair<f64>.mean() = {}", f.mean());
    // Pair::new(1, 2).mean();      // ❌ E0599: no method named `mean` found for struct `Pair<{integer}>`

    let pe = Pair::new(email(), email());
    println!("Pair<Email> có first.address = {}", pe.first.address);
    // pe.larger();                  // ❌ E0599: method `larger` exists but its trait bounds were not satisfied

    // Pair::new(1, "hai");          // ❌ E0308: mismatched types (first và second cùng là T)
    let l = Labeled {
        label: "nhiệt độ",
        value: 36.6,
    };
    println!("{l:?}, {} = {}", l.label, l.value);

    // Bạn đã dùng kiểu generic từ đầu: Vec<T>, HashMap<K, V>, và hai enum quen thuộc:
    //
    //   enum Option<T>    { Some(T), None }
    //   enum Result<T, E> { Ok(T), Err(E) }
}

// ─────────────────────────────────────────────────────────────────────────────
// Các trait chuẩn hay gặp, và `derive` để compiler tự viết impl cho bạn:
//
//   Debug       {:?}                         C#: ToString() để debug, Python: __repr__
//   Clone       .clone(), sao chép sâu       C++: copy constructor
//   Copy        gán = sao chép, không move   (chỉ cho kiểu nhỏ, mọi field đều Copy, bài 02)
//   PartialEq   == và !=                     C#: Equals, Python: __eq__
//   Eq          "== có tính phản xạ"         f64 KHÔNG có Eq vì NaN != NaN
//   PartialOrd  < <= > >=                    Python: __lt__ ...
//   Ord         thứ tự toàn phần, .cmp()     cần để .sort(), làm khoá BTreeMap
//   Hash        băm được                     cần (cùng Eq) để làm khoá HashMap
//   Default     Kiểu::default()              C#: default(T)
//
// Display ({}) thì KHÔNG derive được: thông báo cho người dùng phải tự viết (bài 05).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
struct Date {
    year: u16, // derive(PartialOrd, Ord) so sánh theo THỨ TỰ KHAI BÁO field:
    month: u8, // year trước, rồi month, rồi day. Đổi thứ tự field là đổi thứ tự sắp xếp.
    day: u8,
}

impl fmt::Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:02}/{:02}/{}", self.day, self.month, self.year)
    }
}

fn derive_std_traits() {
    section("6. Trait chuẩn và derive");

    let a = Date {
        year: 2026,
        month: 12,
        day: 4,
    };
    let b = Date {
        year: 2027,
        month: 1,
        day: 1,
    };
    let c = a; // Copy: `a` vẫn dùng được
    println!("a = {a}, debug = {a:?}");
    println!("a == c: {}, a < b: {}, max = {}", a == c, a < b, a.max(b));

    let mut dates = vec![b, a, Date::default()];
    dates.sort(); // cần Ord
    println!("sort: {dates:?}");

    let mut events: HashMap<Date, &str> = HashMap::new(); // khoá cần Hash + Eq
    events.insert(a, "học bài 06");
    println!("events[a] = {:?}", events.get(&a));

    // f64 chỉ có PartialOrd (NaN không so sánh được với gì), nên không .sort() được:
    let mut xs = vec![2.5, -1.0, 9.0];
    // xs.sort();                    // ❌ E0277: the trait bound `f64: Ord` is not satisfied
    xs.sort_by(f64::total_cmp); // truyền tên một hàm có sẵn làm tiêu chí (bài 07 học kỹ)
    println!("f64 sort_by(total_cmp): {xs:?}");

    // derive chỉ chạy khi MỌI field đều có trait đó:
    //   #[derive(Clone, Copy)] struct User { name: String }
    //   ❌ E0204: the trait `Copy` cannot be implemented for this type (String không Copy)
}

// ─────────────────────────────────────────────────────────────────────────────
// Thứ tự tự định nghĩa: implement Ord bằng tay khi thứ tự của derive không phải điều bạn muốn.
#[derive(Debug, PartialEq, Eq)]
struct Task {
    title: String,
    priority: u8,
}

impl Ord for Task {
    // `cmp` trả về enum Ordering { Less, Equal, Greater }: "self đứng trước, bằng, hay đứng sau other".
    fn cmp(&self, other: &Self) -> Ordering {
        // Ưu tiên CAO xếp trước, nên so sánh rồi đảo ngược bằng `.reverse()`.
        // Cùng ưu tiên thì `.then(...)` dùng tiêu chí thứ hai: tên theo A-Z.
        self.priority
            .cmp(&other.priority)
            .reverse()
            .then(self.title.cmp(&other.title))

        // Cách viết dài tương đương, bằng match:
        //   match other.priority.cmp(&self.priority) {
        //       Ordering::Equal => self.title.cmp(&other.title),
        //       khac => khac,
        //   }
    }
}

// PartialOrd phải nhất quán với Ord. Cách chuẩn: gọi lại `cmp`.
impl PartialOrd for Task {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn task(title: &str, priority: u8) -> Task {
    Task {
        title: title.to_string(),
        priority,
    }
}

fn custom_ordering() {
    section("7. Tự implement Ord");

    println!(
        "1.cmp(&2) = {:?}, \"b\".cmp(\"a\") = {:?}",
        1.cmp(&2),
        "b".cmp("a")
    );

    let mut tasks = vec![
        task("viết test", 1),
        task("sửa bug", 3),
        task("deploy", 3),
        task("đọc docs", 2),
    ];
    tasks.sort(); // dùng Ord vừa viết
    for t in &tasks {
        println!("  [{}] {}", t.priority, t.title);
    }

    // Quy tắc: `a.cmp(&b) == Equal` phải đúng khi và chỉ khi `a == b`. Ở đây Eq derive so sánh
    // cả hai field và cmp cũng xét cả hai field, nên nhất quán. Nếu cmp chỉ xét priority, hai task
    // khác tên sẽ "bằng nhau" theo cmp mà khác nhau theo ==, và sort / BTreeMap sẽ cư xử lạ.
}

// ─────────────────────────────────────────────────────────────────────────────
// Nạp chồng toán tử: mỗi toán tử ứng với một trait trong std::ops.
//
//   a + b  Add      a - b  Sub      a * b  Mul      a / b  Div      a % b  Rem
//   -a     Neg      !a     Not      a += b AddAssign (tương tự SubAssign...)
//   a[i]   Index    a == b PartialEq            a < b  PartialOrd
//
// Không nạp chồng được `=`, `&&`, `||`, `.`. So với C++ (`operator+`) và C# (`static operator +`),
// Rust giới hạn hơn: chỉ những toán tử có trait mới nạp chồng được.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Money {
    dong: i64,
}

impl Add for Money {
    type Output = Money; // kết quả của `a + b` có kiểu gì (associated type, phần 9)

    fn add(self, rhs: Money) -> Money {
        Money {
            dong: self.dong + rhs.dong,
        }
    }
}

// `Mul<i64>`: vế phải là i64. Trait `Add` ở trên thật ra là `Add<Money>`, vì vế phải mặc định là Self.
impl Mul<i64> for Money {
    type Output = Money;

    fn mul(self, k: i64) -> Money {
        Money {
            dong: self.dong * k,
        }
    }
}

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}đ", self.dong)
    }
}

fn operator_overloading() {
    section("8. Nạp chồng toán tử");

    let coffee = Money { dong: 35_000 };
    let cake = Money { dong: 20_000 };
    println!("coffee + cake = {}", coffee + cake);
    println!("coffee * 3 = {}", coffee * 3);

    // println!("{}", 3 * coffee);
    // ❌ E0277: cannot multiply `{integer}` by `Money`
    // `3 * coffee` gọi `i64::mul(3, coffee)`, tức cần `impl Mul<Money> for i64`. Viết được, vì
    // Money là kiểu của bạn (xem phần 11).
}

// ─────────────────────────────────────────────────────────────────────────────
// Associated item: những thứ "đi kèm" một kiểu hoặc một trait.
//   - hằng liên kết:    `Money::ZERO`
//   - hàm liên kết:     `Pair::new(...)`, `Date::default()` (không có self, gọi bằng `::`)
//   - kiểu liên kết:    `type Output` của Add, `type Err` của FromStr. Người implement chọn kiểu.
impl Money {
    const ZERO: Money = Money { dong: 0 };
}

#[derive(Debug, PartialEq)]
struct Rgb {
    r: u8,
    g: u8,
    b: u8,
}

// FromStr là trait đứng sau `.parse()`. `"5".parse::<i32>()` chạy được vì i32 implement FromStr.
// Implement nó cho Rgb thì `"#ff8800".parse::<Rgb>()` cũng chạy.
impl FromStr for Rgb {
    type Err = String; // mỗi kiểu tự chọn kiểu lỗi khi parse

    // `Self` là Rgb, `Self::Err` là String.
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let hex = s.strip_prefix('#').ok_or("thiếu dấu # ở đầu")?; // &str -> String nhờ From
        if hex.len() != 6 || !hex.is_ascii() {
            return Err(format!("cần đúng 6 chữ số hex, nhận {hex:?}"));
        }
        Ok(Rgb {
            r: hex_byte(&hex[0..2])?,
            g: hex_byte(&hex[2..4])?,
            b: hex_byte(&hex[4..6])?,
        })
    }
}

fn hex_byte(s: &str) -> Result<u8, String> {
    match u8::from_str_radix(s, 16) {
        Ok(v) => Ok(v),
        Err(e) => Err(format!("{s:?}: {e}")),
    }
}

fn associated_items() {
    section("9. Associated item: const, fn, type; và FromStr");

    println!("Money::ZERO = {}", Money::ZERO);
    println!(
        "\"#ff8800\".parse::<Rgb>() = {:?}",
        "#ff8800".parse::<Rgb>()
    );
    println!("\"ff8800\".parse::<Rgb>() = {:?}", "ff8800".parse::<Rgb>());
    println!(
        "\"#ff88zz\".parse::<Rgb>() = {:?}",
        "#ff88zz".parse::<Rgb>()
    );
    // Gọi thẳng cũng được, `parse` chỉ là cách viết tiện:
    println!(
        "Rgb::from_str(\"#000000\") = {:?}",
        Rgb::from_str("#000000")
    );

    // Bài 07 sẽ gặp kiểu liên kết nổi tiếng nhất: `type Item` của trait Iterator.
}

// ─────────────────────────────────────────────────────────────────────────────
// Trait object: `dyn Trait` là "một giá trị thuộc kiểu NÀO ĐÓ có implement Trait, chỉ biết lúc chạy".

fn broadcast(list: &[&dyn Notifier], msg: &str) {
    for n in list {
        println!("  [{}] {}", n.channel(), n.send(msg));
    }
}

fn pick(urgent: bool) -> Box<dyn Notifier> {
    if urgent {
        Box::new(sms()) // hai nhánh khác kiểu vẫn được: cả hai đều thành Box<dyn Notifier>
    } else {
        Box::new(email())
    }
}

fn trait_objects() {
    section("10. Trait object: dyn Trait");

    // Vec chỉ chứa được MỘT kiểu:
    //   let v = vec![email(), sms()];   // ❌ E0308: mismatched types
    // Generic cũng không giúp được, vì T chỉ là một kiểu. Cần trait object:
    let notifiers: Vec<Box<dyn Notifier>> = vec![Box::new(email()), Box::new(sms())];
    for n in &notifiers {
        println!("  [{}] {}", n.channel(), n.send("bảo trì lúc 22h"));
    }

    // Chỉ mượn thì không cần Box, `&dyn Trait` cũng là trait object:
    let e = email();
    let s = sms();
    broadcast(&[&e, &s], "mượn bằng &dyn");

    println!("pick(true).channel() = {}", pick(true).channel());

    // `dyn Notifier` không biết kích thước lúc biên dịch (Email và Sms to nhỏ khác nhau), nên luôn
    // nằm sau một con trỏ: &dyn, Box<dyn> (bài 08 học kỹ Box). Con trỏ đó là "con trỏ béo": một
    // con trỏ tới dữ liệu, một con trỏ tới vtable. Giống hệt cơ chế hàm virtual của C++.
    //
    //                       generic / impl Trait            dyn Trait
    //   chọn hàm khi nào    lúc biên dịch (static)          lúc chạy, qua vtable (dynamic)
    //   giống               C++ template                    C++ virtual, C# interface
    //   trộn nhiều kiểu     không                           được
    //   chi phí             sinh nhiều bản code             gọi gián tiếp, khó inline
    //
    // Mặc định hãy dùng generic. Dùng dyn khi cần trộn nhiều kiểu trong một danh sách, hoặc chọn
    // kiểu lúc chạy. Bài 05 bạn đã dùng `Box<dyn Error>`: chính là trait object của trait Error.
    //
    // Không phải trait nào cũng làm được dyn. Trait có method generic, hoặc method trả về Self
    // (như Clone), thì không:   Box<dyn Clone>   // ❌ E0038: the trait `Clone` is not dyn compatible
}

// ─────────────────────────────────────────────────────────────────────────────
// Orphan rule: chỉ được `impl Trait for Kiểu` khi trait HOẶC kiểu là của crate bạn.
//
//   impl fmt::Display for Vec<i32> { ... }
//   ❌ E0117: only traits defined in the current crate can be implemented for types defined
//      outside of the crate
//
// Lý do: nếu hai crate cùng impl Display cho Vec<i32>, compiler không biết chọn bản nào.
// Cách lách: bọc kiểu của người khác vào một tuple struct của mình (newtype, bài 03).
struct Scores(Vec<i32>);

impl fmt::Display for Scores {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "điểm:")?; // write! trả về fmt::Result, nên dùng `?` được (bài 05)
        for s in &self.0 {
            write!(f, " {s}")?;
        }
        Ok(())
    }
}

fn orphan_rule() {
    section("11. Orphan rule và newtype");

    let s = Scores(vec![8, 9, 10]);
    println!("{s}");
    // Ngược lại, implement trait CỦA BẠN cho kiểu có sẵn thì được (Parity cho i32 ở phần 1),
    // và implement trait có sẵn cho kiểu của bạn cũng được (Display cho Date ở phần 6).
}

// ─────────────────────────────────────────────────────────────────────────────
// Lifetime: tên đặt cho "khoảng thời gian một tham chiếu còn hợp lệ".
//
//   C / C++:   trả về con trỏ tới biến cục bộ vẫn biên dịch được, chạy thì UB (dangling pointer).
//   C# / Py:   GC giữ đối tượng sống chừng nào còn người trỏ tới, nên không có vấn đề này.
//   Rust:      không có GC, nên compiler (borrow checker) chứng minh mọi tham chiếu đều không sống
//              lâu hơn dữ liệu nó trỏ tới. Lifetime annotation là thông tin bạn cung cấp để nó làm việc đó.
//
// Annotation KHÔNG làm biến sống lâu hơn hay ngắn hơn. Nó chỉ mô tả mối liên hệ giữa các tham chiếu.

// Kết quả có thể là `a` hoặc `b`, compiler không biết trước. `'a` nói: kết quả sống được bằng
// phần NGẮN HƠN trong hai lifetime của a và b.
fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.chars().count() >= b.chars().count() {
        a
    } else {
        b
    }
}
// Bỏ `'a` đi:
//   fn longest(a: &str, b: &str) -> &str
//   ❌ E0106: missing lifetime specifier
//   help: this function's return type contains a borrowed value, but the signature does not say
//         whether it is borrowed from `a` or `b`

// Kết quả chỉ mượn từ `a`, nên chỉ `a` cần cùng lifetime với kết quả. `b` tự do.
fn first_of<'a>(a: &'a str, _b: &str) -> &'a str {
    a
}

// Phần lớn thời gian bạn không phải viết lifetime, nhờ ba luật lifetime elision:
//   1. Mỗi tham số là tham chiếu được một lifetime riêng.
//   2. Nếu chỉ có ĐÚNG MỘT lifetime đầu vào, kết quả nhận lifetime đó.
//   3. Nếu có `&self` hoặc `&mut self`, kết quả nhận lifetime của self.
// Nên hàm sau không cần viết gì (luật 2), dù thật ra nó là `fn first_word<'a>(s: &'a str) -> &'a str`:
fn first_word(s: &str) -> &str {
    s.split_whitespace().next().unwrap_or_default() // chuỗi không có từ nào: trả về ""
}

// Generic, trait bound và lifetime đi chung trong một chữ ký: lifetime khai báo trước.
fn longest_with_note<'a, T: fmt::Display>(a: &'a str, b: &'a str, note: T) -> &'a str {
    println!("  ghi chú: {note}");
    longest(a, b)
}

fn lifetimes() {
    section("12. Lifetime");

    // Lỗi kinh điển: tham chiếu sống lâu hơn dữ liệu.
    //   let r;
    //   {
    //       let x = 5;
    //       r = &x;          // ❌ E0597: `x` does not live long enough
    //   }                    //    x bị huỷ ở đây, mà r vẫn còn được dùng bên dưới
    //   println!("{r}");

    let s1 = String::from("một chuỗi khá dài");
    {
        let s2 = String::from("ngắn");
        let result = longest(&s1, &s2);
        println!("longest = {result:?}"); // OK: dùng result khi s1, s2 đều còn sống
    }

    // Còn thế này thì không:
    //   let result;
    //   {
    //       let s2 = String::from("ngắn");
    //       result = longest(&s1, &s2);   // ❌ E0597: `s2` does not live long enough
    //   }
    //   println!("{result}");
    // Thực tế result trỏ vào s1 (dài hơn), nhưng compiler chỉ nhìn CHỮ KÝ: `'a` nói kết quả có thể
    // mượn từ s2, nên nó không được sống lâu hơn s2. Borrow checker chỉ đọc chữ ký, không đọc thân hàm.

    let result;
    {
        let s2 = String::from("ngắn");
        result = first_of(&s1, &s2); // OK: chữ ký nói kết quả chỉ mượn từ tham số đầu
    }
    println!("first_of = {result:?}");

    println!("first_word = {:?}", first_word("  xin chào"));
    println!("{:?}", longest_with_note("ab", "abc", 42));

    // Không thể trả về tham chiếu tới biến cục bộ, lifetime nào cũng không cứu được:
    //   fn make() -> &str { let s = String::from("x"); &s }
    //   ❌ E0106: missing lifetime specifier (help gợi ý thêm `'static`)
    //   Làm theo gợi ý, viết `-> &'static str`, thì lại ra:
    //   ❌ E0515: cannot return reference to local variable `s`
    // Cách đúng: trả về String (chuyển ownership ra ngoài).

    // `'static`: sống suốt chương trình. Chuỗi literal có kiểu `&'static str` vì nằm sẵn trong
    // file nhị phân. Khi compiler gợi ý thêm `'static` để hết lỗi, thường đó KHÔNG phải cách sửa đúng.
    let hello: &'static str = "xin chào";
    println!("{hello}");
}

// ─────────────────────────────────────────────────────────────────────────────
// Struct chứa tham chiếu phải ghi lifetime: "KeyValue không được sống lâu hơn chuỗi nó mượn".
// Lợi ích: không phải copy chuỗi (không cấp phát). Đổi lại: struct bị buộc vào dữ liệu gốc.
#[derive(Debug)]
struct KeyValue<'a> {
    key: &'a str,
    value: &'a str,
}

impl<'a> KeyValue<'a> {
    fn parse(line: &'a str) -> Option<KeyValue<'a>> {
        let (k, v) = line.split_once('=')?;
        Some(KeyValue {
            key: k.trim(),
            value: v.trim(),
        })
    }

    // Trả về `&'a str`: kết quả mượn từ DỮ LIỆU GỐC (`line`), không mượn từ struct.
    fn value(&self) -> &'a str {
        self.value
    }

    // Không ghi gì thì theo luật elision 3, kết quả mượn từ `self`, tức chỉ dùng được chừng nào
    // struct còn sống. Vẫn đúng, nhưng chặt hơn cần thiết.
    fn key_tied_to_self(&self) -> &str {
        self.key
    }
}

fn lifetimes_in_structs() {
    section("13. Struct chứa tham chiếu");

    let text = String::from("host = localhost");

    let value;
    {
        let kv = KeyValue::parse(&text).expect("dòng mẫu luôn có dấu =");
        println!("{kv:?}, key = {}", kv.key_tied_to_self());
        value = kv.value();
        // let key = kv.key_tied_to_self();   // nếu giữ `key` ra ngoài khối này:
    } // kv bị huỷ ở đây                     // ❌ E0597: `kv` does not live long enough
    println!("value vẫn dùng được: {value:?}  (vì nó mượn `text`, không mượn `kv`)");

    // Struct không được sống lâu hơn dữ liệu nó mượn:
    //   let kv;
    //   {
    //       let line = String::from("a = b");
    //       kv = KeyValue::parse(&line);   // ❌ E0597: `line` does not live long enough
    //   }
    //   println!("{kv:?}");

    // Lời khuyên: khi mới học, cho struct SỞ HỮU dữ liệu (String, Vec) để khỏi phải ghi lifetime.
    // Dùng &str trong struct khi thật sự muốn tránh copy, như parser hay tokenizer (bài tập 12).
}
