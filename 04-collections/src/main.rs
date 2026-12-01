//! Bài 04 — Collections: `Vec`, `String`, `HashMap`.
//!
//! Chạy demo:   cargo run -p collections
//! Làm bài tập: src/exercises.rs, rồi chạy `cargo test -p collections`
//!
//! Như các bài trước, thử bỏ comment các dòng ❌ để xem compiler báo lỗi gì.

mod exercises;

use std::collections::HashMap; // HashMap không nằm trong prelude, phải `use` (Vec và String thì có sẵn)

fn main() {
    vec_basics();
    vec_access();
    vec_iterate();
    vec_borrow_checker();
    vec_ownership();
    string_building();
    string_utf8();
    string_methods();
    hashmap_basics();
    hashmap_entry();
    hashmap_ownership();
}

fn section(title: &str) {
    println!("\n=== {title} ===");
}

// ─────────────────────────────────────────────────────────────────────────────
fn vec_basics() {
    section("1. Vec<T>: mảng động");

    // Vec<T> tương đương std::vector<T> (C++), List<T> (C#), list (Python, nhưng chỉ một kiểu T).
    // Bên trong là đúng 3 thứ nằm trên stack: con trỏ tới vùng heap, len, capacity.
    let mut v: Vec<i32> = Vec::new(); // vec rỗng thì phải ghi kiểu, vì compiler chưa đoán được
    v.push(1);
    v.push(2);
    v.push(3);
    println!("v = {v:?}, len = {}, capacity = {}", v.len(), v.capacity());

    // Macro vec! giống initializer list: kiểu được suy ra từ phần tử.
    let w = vec![10, 20, 30];
    let zeros = vec![0u8; 5]; // 5 phần tử, đều là 0 (như std::vector<uint8_t>(5, 0))
    println!("w = {w:?}, zeros = {zeros:?}");

    // Biết trước số phần tử thì cấp phát trước, tránh realloc nhiều lần (như reserve()).
    let mut big = Vec::with_capacity(100);
    for i in 0..100 {
        big.push(i * i);
    }
    println!("big: len = {}, capacity = {}", big.len(), big.capacity());

    // pop trả về Option<T>: vec rỗng thì None, không phải UB như vector::pop_back() của C++.
    println!("v.pop() = {:?}, v = {v:?}", v.pop());
    let mut empty: Vec<i32> = Vec::new();
    println!("empty.pop() = {:?}", empty.pop());

    // Các thao tác hay dùng khác:
    let mut nums = vec![5, 3, 8, 3, 1];
    nums.insert(1, 99); // chèn vào vị trí 1, đẩy các phần tử sau lùi lại: O(n)
    println!("insert(1, 99): {nums:?}");
    let removed = nums.remove(1); // lấy ra phần tử ở vị trí 1: O(n)
    println!("remove(1) = {removed}, nums = {nums:?}");
    nums.sort();
    println!("sort: {nums:?}");
    nums.dedup(); // chỉ xoá các phần tử trùng ĐỨNG CẠNH NHAU (như std::unique), nên thường sort trước
    println!("dedup: {nums:?}");
    println!("contains(&8) = {}", nums.contains(&8)); // nhận tham chiếu, không phải giá trị
    nums.clear();
    println!("clear: {nums:?}, is_empty = {}", nums.is_empty());
}

// ─────────────────────────────────────────────────────────────────────────────
fn vec_access() {
    section("2. Truy cập phần tử: [i] và .get(i)");

    let v = vec![10, 20, 30];

    // v[i]: ngoài phạm vi thì PANIC (luôn kiểm tra bounds, khác operator[] của C++ là UB).
    println!("v[0] = {}", v[0]);
    // println!("{}", v[10]); // 💥 panic: index out of bounds: the len is 3 but the index is 10

    // v.get(i): trả về Option<&T>, không bao giờ panic. Dùng khi index có thể sai.
    match v.get(10) {
        Some(x) => println!("v.get(10) = {x}"),
        None => println!("v.get(10) = None"),
    }
    if let Some(x) = v.get(1) {
        println!("v.get(1) = {x}");
    }

    // first() / last() cũng trả về Option<&T>.
    println!("first = {:?}, last = {:?}", v.first(), v.last());

    // Index luôn có kiểu usize. Dùng i32 làm index là lỗi biên dịch, không tự ép kiểu.
    let i: i32 = 1;
    // println!("{}", v[i]); // ❌ error[E0277]: the type `[{integer}]` cannot be indexed by `i32`
    println!("v[i as usize] = {}", v[i as usize]);

    // Slice của Vec: giống bài 02. &Vec<T> tự chuyển thành &[T] khi cần (deref coercion),
    // nên hàm nhận &[T] dùng được cho cả Vec lẫn mảng. Đây là lý do bài tập nhận &[i32].
    let middle: &[i32] = &v[1..];
    println!("&v[1..] = {middle:?}, sum = {}", sum(&v));
}

fn sum(xs: &[i32]) -> i32 {
    let mut total = 0;
    for x in xs {
        total += x;
    }
    total
}

// ─────────────────────────────────────────────────────────────────────────────
fn vec_iterate() {
    section("3. Duyệt Vec: &v, &mut v, v");

    let mut v = vec![1, 2, 3];

    // for x in &v: mượn đọc, x có kiểu &i32.
    for x in &v {
        print!("{x} ");
    }
    println!();

    // for x in &mut v: mượn sửa, x có kiểu &mut i32, phải viết *x để sửa giá trị.
    // (Như duyệt bằng con trỏ trong C: `for (int *p = a; ...; p++) *p *= 10;`)
    for x in &mut v {
        *x *= 10;
    }
    println!("sau khi nhân 10: {v:?}");

    // Cần cả index thì dùng .iter().enumerate(), giống enumerate() của Python.
    for (i, x) in v.iter().enumerate() {
        println!("  v[{i}] = {x}");
    }

    // for x in v: MOVE cả Vec vào vòng lặp. Sau đó v không dùng được nữa.
    // Với Vec<String> thì đây là cách lấy được từng String ra (có quyền sở hữu).
    for x in v {
        print!("{x} ");
    }
    println!();
    // println!("{v:?}"); // ❌ error[E0382]: borrow of moved value: `v`
}

// ─────────────────────────────────────────────────────────────────────────────
fn vec_borrow_checker() {
    section("4. Vec và borrow checker: hết lỗi iterator invalidation");

    let mut v = vec![1, 2, 3];

    // Trong C++ đoạn này compile được nhưng là UB:
    //   int& first = v[0];
    //   v.push_back(4);     // có thể realloc, `first` trỏ vào vùng nhớ đã free
    //   std::cout << first;
    // Rust chặn ngay lúc biên dịch: đang có & (mượn đọc) thì không được &mut (push).
    let first = &v[0];
    // v.push(4); // ❌ error[E0502]: cannot borrow `v` as mutable because it is also borrowed as immutable
    println!("first = {first}");
    v.push(4); // OK: `first` không còn được dùng sau dòng println ở trên
    println!("v = {v:?}");

    // Tương tự, không được sửa Vec trong khi đang duyệt nó:
    // for x in &v {
    //     v.push(*x); // ❌ error[E0502]: cannot borrow `v` as mutable because it is also borrowed as immutable
    // }
    // Python cũng cấm điều này với dict ("dictionary changed size during iteration") nhưng lúc chạy,
    // C# thì ném InvalidOperationException lúc chạy. Rust bắt được lúc biên dịch.

    // Cách làm đúng: ghi ra một Vec khác, rồi gộp vào sau.
    let mut extra = Vec::new();
    for x in &v {
        extra.push(*x * 100);
    }
    v.extend(extra); // extend nhận quyền sở hữu `extra` và đẩy từng phần tử vào v
    println!("v = {v:?}");
}

// ─────────────────────────────────────────────────────────────────────────────
fn vec_ownership() {
    section("5. Vec chứa kiểu không Copy (Vec<String>)");

    let mut names = vec![
        String::from("An"),
        String::from("Bình"),
        String::from("Chi"),
    ];

    // Không được move một phần tử ra khỏi Vec bằng index: Vec sẽ có một "lỗ hổng".
    // let s = names[0]; // ❌ error[E0507]: cannot move out of index of `Vec<String>`

    // Ba cách hợp lệ:
    let borrowed: &String = &names[0]; // 1. mượn
    println!("mượn: {borrowed}");
    let copied: String = names[0].clone(); // 2. clone (tốn cấp phát mới)
    println!("clone: {copied}");
    let taken: String = names.remove(0); // 3. lấy hẳn ra khỏi Vec (Vec co lại)
    println!("remove: {taken}, names còn {names:?}");

    // swap_remove(i): lấy phần tử i ra và đưa phần tử CUỐI vào chỗ trống. O(1) nhưng đổi thứ tự.
    let mut letters = vec!['a', 'b', 'c', 'd'];
    let b = letters.swap_remove(1);
    println!("swap_remove(1) = {b:?}, letters = {letters:?}");

    // push một String vào Vec là MOVE String vào Vec.
    let s = String::from("Dũng");
    names.push(s);
    // println!("{s}"); // ❌ error[E0382]: borrow of moved value: `s`
    println!("names = {names:?}");

    // Vec chỉ chứa một kiểu T. Muốn chứa nhiều loại thì dùng enum của bài 03.
    #[derive(Debug)]
    enum Cell {
        Int(i64),
        Text(String),
    }
    let row = vec![Cell::Int(1), Cell::Text(String::from("một")), Cell::Int(2)];
    println!("row = {row:?}");
    for cell in &row {
        match cell {
            Cell::Int(n) => println!("  số: {n}"),
            Cell::Text(t) => println!("  chữ: {t}"),
        }
    }
}

// ─────────────────────────────────────────────────────────────────────────────
fn string_building() {
    section("6. String: tạo và nối chuỗi");

    // Nhắc lại bài 02: String = chuỗi sở hữu trên heap (thực chất là Vec<u8> chứa UTF-8 hợp lệ),
    // &str = mượn một đoạn chuỗi. Hàm nên NHẬN &str và TRẢ VỀ String khi phải tạo chuỗi mới.
    let mut s = String::new();
    s.push_str("xin"); // nối &str
    s.push(' '); // nối một char (dấu nháy đơn)
    s.push_str("chào");
    println!("s = {s:?}");

    // Ba cách tạo String từ &str, kết quả như nhau:
    let a = String::from("a");
    let b = "b".to_string();
    let c = "c".to_owned();
    println!("{a} {b} {c}");

    // Toán tử +: vế trái là String và bị MOVE, vế phải là &str.
    // (Chữ ký thực sự là `fn add(self, s: &str) -> String`: dùng lại bộ nhớ của vế trái.)
    let hello = String::from("hello");
    let world = String::from(" world");
    let hw = hello + &world; // &String tự chuyển thành &str
    // println!("{hello}"); // ❌ error[E0382]: borrow of moved value: `hello`
    println!("hw = {hw}, world vẫn còn = {world:?}");

    // Nối nhiều thứ thì dùng format!: dễ đọc hơn, không move gì cả (như f-string của Python).
    let x = 3;
    let msg = format!("{hw}! x = {x}, x² = {}", x * x);
    println!("{msg}");

    // join trên slice (mảng, Vec) chứa &str hoặc String, giống " ".join(list) của Python.
    let words = ["một", "hai", "ba"];
    println!("join: {:?}", words.join(", "));
}

// ─────────────────────────────────────────────────────────────────────────────
fn string_utf8() {
    section("7. String là UTF-8: byte khác ký tự");

    let s = String::from("Việt");

    // len() là số BYTE, không phải số ký tự. 'ệ' tốn 3 byte trong UTF-8.
    println!(
        "{s:?}: len() = {} byte, chars().count() = {} ký tự",
        s.len(),
        s.chars().count()
    );

    // Không có s[i]: vì lấy byte thứ i thì có thể rơi vào giữa một ký tự, còn lấy ký tự
    // thứ i thì phải duyệt từ đầu (O(n)), Rust không muốn giấu chi phí đó sau dấu [].
    // let c = s[0]; // ❌ error[E0277]: the type `str` cannot be indexed by `{integer}`

    // Duyệt theo ký tự (char = 4 byte, một Unicode scalar value, như char32_t của C++):
    for c in s.chars() {
        print!("[{c}] ");
    }
    println!();

    // Duyệt theo byte:
    for b in s.bytes() {
        print!("{b:#04x} ");
    }
    println!();

    // char_indices(): mỗi ký tự kèm vị trí BYTE nơi nó bắt đầu. Dùng để cắt slice cho đúng.
    for (i, c) in s.char_indices() {
        print!("{i}:{c} ");
    }
    println!();

    // Slice &s[a..b] tính theo BYTE. Cắt vào giữa một ký tự là PANIC lúc chạy.
    println!("&s[0..2] = {:?}", &s[0..2]); // "Vi": 2 byte đầu đều là ASCII
    // println!("{}", &s[0..3]); // 💥 panic: byte index 3 is not a char boundary; it is inside 'ệ'
    println!("&s[0..5] = {:?}", &s[0..5]); // "Việ": 'ệ' nằm ở byte 2..5

    // Trong Python 3, str[i] là ký tự thứ i (Python lưu kiểu khác). C# string là UTF-16,
    // nên s.Length cũng không phải số ký tự (emoji tốn 2 đơn vị). Rust nói thẳng: len() là byte.
    let crab = "🦀";
    println!(
        "{crab:?}: len() = {}, chars().count() = {}",
        crab.len(),
        crab.chars().count()
    );

    // Đổi chữ hoa/thường một char trả về một ITERATOR (vì có ký tự biến thành nhiều ký tự).
    let upper: String = 'ß'.to_uppercase().to_string();
    println!("'ß'.to_uppercase() = {upper:?}"); // "SS": một ký tự thành hai
    let mut out = String::new();
    for u in 'đ'.to_uppercase() {
        out.push(u);
    }
    println!("'đ'.to_uppercase() = {out:?}");
    // Trên &str thì đơn giản hơn: trả về String luôn.
    println!(
        "\"Tiếng Việt\".to_uppercase() = {:?}",
        "Tiếng Việt".to_uppercase()
    );
}

// ─────────────────────────────────────────────────────────────────────────────
fn string_methods() {
    section("8. Các method hay dùng của &str");

    let text = "  Rust là ngôn ngữ   hệ thống  ";
    println!("trim:        {:?}", text.trim());
    println!("contains:    {}", text.contains("ngôn ngữ"));
    println!("starts_with: {}", text.trim().starts_with("Rust"));
    println!("replace:     {:?}", text.trim().replace("Rust", "C++"));

    // split_whitespace(): tách theo khoảng trắng, bỏ qua mọi khoảng trắng thừa (như str.split() của Python).
    print!("split_whitespace: ");
    for w in text.split_whitespace() {
        print!("{w:?} ");
    }
    println!();

    // split(',') thì giữ cả phần rỗng (như str.split(',') của Python).
    print!("split(','):       ");
    for part in "a,,b,".split(',') {
        print!("{part:?} ");
    }
    println!();

    // lines(): tách theo dòng, tự bỏ \n (và \r\n).
    for (i, line) in "dòng một\ndòng hai\r\ndòng ba".lines().enumerate() {
        println!("  dòng {i}: {line:?}");
    }

    // trim_matches với một mảng char: bỏ các ký tự đó ở hai đầu.
    println!(
        "trim_matches: {:?}",
        "...xin chào!?".trim_matches(['.', '!', '?'])
    );

    // Mấy method trả về String mới thay vì sửa tại chỗ: to_uppercase, to_lowercase, replace.
    let lower = "XIN CHÀO".to_lowercase();
    println!("to_lowercase: {lower:?}");

    // Kiểm tra một char:
    for c in ['a', 'Ă', '7', ' ', '!'] {
        println!(
            "  {c:?}: alphabetic = {}, numeric = {}, whitespace = {}, uppercase = {}",
            c.is_alphabetic(),
            c.is_numeric(),
            c.is_whitespace(),
            c.is_uppercase()
        );
    }
}

// ─────────────────────────────────────────────────────────────────────────────
fn hashmap_basics() {
    section("9. HashMap<K, V>");

    // Như std::unordered_map (C++), Dictionary<K, V> (C#), dict (Python).
    let mut scores: HashMap<String, u32> = HashMap::new();

    // insert trả về Option<V>: giá trị CŨ nếu key đã tồn tại.
    println!("insert An = {:?}", scores.insert(String::from("An"), 80));
    println!(
        "insert Bình = {:?}",
        scores.insert(String::from("Bình"), 65)
    );
    println!(
        "insert An lần nữa = {:?}",
        scores.insert(String::from("An"), 90)
    ); // ghi đè, trả về Some(80)

    // get trả về Option<&V>. Không có chuyện ném KeyError / KeyNotFoundException như Python / C#,
    // cũng không âm thầm tạo phần tử mới như operator[] của std::map.
    // Key là String nhưng tra bằng &str được (không cần tạo String mới chỉ để tra).
    match scores.get("An") {
        Some(s) => println!("An: {s}"),
        None => println!("không có An"),
    }
    println!("get(\"Chi\") = {:?}", scores.get("Chi"));

    // map["key"] có tồn tại, nhưng thiếu key thì panic. Không có map["key"] = value để ghi.
    println!("scores[\"Bình\"] = {}", scores["Bình"]);
    // scores["Chi"] = 50; // ❌ error[E0594]: cannot assign to data in an index of `HashMap<String, u32>`

    println!("contains_key(\"Bình\") = {}", scores.contains_key("Bình"));
    println!("remove(\"Bình\") = {:?}", scores.remove("Bình")); // cũng trả về Option<V>
    println!("len = {}", scores.len());

    // Sửa giá trị đang có: get_mut trả về Option<&mut V>.
    if let Some(s) = scores.get_mut("An") {
        *s += 5;
    }
    println!("An sau khi +5: {:?}", scores.get("An"));

    // Duyệt: (key, value) là (&K, &V). THỨ TỰ LÀ NGẪU NHIÊN, và khác nhau giữa các lần chạy
    // (Rust dùng hàm băm có hạt giống ngẫu nhiên để chống tấn công HashDoS).
    // Python 3.7+ dict giữ thứ tự chèn, HashMap thì KHÔNG. Cần thứ tự thì sort hoặc dùng BTreeMap.
    let mut fruits = HashMap::new();
    for (name, price) in [("táo", 30), ("cam", 25), ("xoài", 40), ("ổi", 15)] {
        fruits.insert(name, price);
    }
    print!("thứ tự duyệt (chạy lại vài lần sẽ thấy đổi): ");
    for (name, price) in &fruits {
        print!("{name}={price} ");
    }
    println!();

    // Cách in theo thứ tự: gom key vào Vec rồi sort.
    let mut names: Vec<&str> = Vec::new();
    for name in fruits.keys() {
        names.push(name);
    }
    names.sort();
    // sort chuỗi là so sánh từng byte (tức là theo mã Unicode), không theo bảng chữ cái tiếng Việt:
    // 'ổ' là U+1ED5, lớn hơn 'x', nên "ổi" đứng cuối. Giống strcmp của C.
    println!("đã sort theo tên: {names:?}");
}

// ─────────────────────────────────────────────────────────────────────────────
fn hashmap_entry() {
    section("10. Entry API: đếm tần suất");

    // Bài toán kinh điển: đếm mỗi từ xuất hiện bao nhiêu lần.
    // Python: counts[w] = counts.get(w, 0) + 1     C#: TryGetValue rồi gán lại
    // Rust: entry(key) trả về một "chỗ" trong map, có thể đã có hoặc chưa có giá trị.
    let text = "một hai ba hai ba ba";
    let mut counts: HashMap<&str, u32> = HashMap::new();
    for w in text.split_whitespace() {
        // or_insert(0): chưa có thì chèn 0. Trả về &mut u32 trỏ vào giá trị trong map.
        let count = counts.entry(w).or_insert(0);
        *count += 1;
    }
    println!("counts = {counts:?}");

    // Viết gọn trong một dòng:
    let mut letters: HashMap<char, usize> = HashMap::new();
    for c in "banana".chars() {
        *letters.entry(c).or_insert(0) += 1;
    }
    println!("letters = {letters:?}");

    // Giá trị là Vec: chưa có thì tạo Vec rỗng, rồi push vào. Giống defaultdict(list) của Python.
    let mut by_first: HashMap<char, Vec<&str>> = HashMap::new();
    for w in ["an", "bình", "anh", "bảo", "chi"] {
        let Some(first) = w.chars().next() else {
            continue; // chuỗi rỗng thì bỏ qua
        };
        // or_default() = or_insert(giá trị mặc định của kiểu): 0 cho số, "" cho String, Vec rỗng cho Vec.
        by_first.entry(first).or_default().push(w);
    }
    println!("by_first = {by_first:?}");

    // Vì sao không viết `if !map.contains_key(k) { map.insert(k, 0) } map.get_mut(k) ...`?
    // Được, nhưng phải băm key tới 3 lần. entry() chỉ băm một lần.
}

// ─────────────────────────────────────────────────────────────────────────────
fn hashmap_ownership() {
    section("11. HashMap và ownership");

    // insert MOVE key và value vào map (trừ kiểu Copy như i32, &str).
    let key = String::from("màu");
    let value = String::from("xanh");
    let mut m = HashMap::new();
    m.insert(key, value);
    // println!("{key}"); // ❌ error[E0382]: borrow of moved value: `key`
    println!("m = {m:?}");

    // Map chứa &str thì map không được sống lâu hơn chuỗi gốc (sẽ học kỹ ở bài lifetime).
    // Trong bài tập, hàm trả về HashMap<String, _> để map tự sở hữu dữ liệu của nó.

    // Giống Vec: đang giữ tham chiếu vào map thì không được sửa map.
    let v = m.get("màu");
    // m.insert(String::from("cỡ"), String::from("lớn")); // ❌ error[E0502]: cannot borrow `m` as mutable because it is also borrowed as immutable
    println!("v = {v:?}");
    m.insert(String::from("cỡ"), String::from("lớn")); // OK: v không còn được dùng
    println!("m có {} phần tử", m.len());
}
