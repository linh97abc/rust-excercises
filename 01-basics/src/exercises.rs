//! Bài tập bài 01. Thay mỗi `todo!()` bằng code của bạn, rồi chạy:
//!
//!     cargo test -p basics              # chạy tất cả
//!     cargo test -p basics fibonacci    # chỉ chạy test có tên chứa "fibonacci"
//!
//! Ràng buộc: chỉ dùng kiến thức của bài 01 (biến, kiểu, hàm, if/loop/while/for).
//! Chưa dùng Vec hay các method iterator như .sum() / .map(), vì chúng nằm ở bài sau.
//!
//! `todo!()` là macro panic với thông báo "not yet implemented". Nó có kiểu `!` (never)
//! nên đứng thay được cho mọi kiểu trả về, nhờ vậy file compile được khi chưa làm bài.

// Tắt cảnh báo "tham số chưa dùng" khi bài còn là todo!(). Làm xong thì có thể xoá dòng này.
#![allow(unused_variables, dead_code)]

/// Bài 1: Đổi độ C sang độ F, theo công thức F = C × 9/5 + 32.
pub fn celsius_to_fahrenheit(c: f64) -> f64 {
    c * 9.0 / 5.0 + 32.0
}

/// Bài 2: Số Fibonacci thứ n, với F(0) = 0, F(1) = 1. Dùng vòng lặp, không đệ quy.
/// Lưu ý: F(93) là số Fibonacci lớn nhất vừa u64. Nếu vòng lặp lỡ tính dư thêm F(94)
/// thì sẽ panic vì tràn số (ở chế độ debug).
pub fn fibonacci(n: u32) -> u64 {
    let mut f0 = 0u64;
    let mut f1 = 1u64;

    if n == 0 {
        return 0u64;
    }

    for i in 1..n {
        let tmp = f1;
        f1 += f0;
        f0 = tmp;
    }

    f1
}

/// Bài 3: Kiểm tra n có phải số nguyên tố không.
/// Gợi ý: chỉ cần thử các ước d với d * d <= n.
pub fn is_prime(n: u32) -> bool {
    if n == 1 {
        return false;
    }

    if n == 2 {
        return true;
    }

    if (n % 2) == 0 {
        return false;
    }

    for i in 2..n {
        if (i % 2) == 0 {
            continue;
        }

        if (i as u64 * i as u64) > (n as u64) {
            break;
        }

        if n % i == 0 {
            return false;
        }
    }

    true
}

/// Bài 4: Tổng các chữ số của n. Ví dụ 1234 → 10.
pub fn sum_of_digits(n: u64) -> u64 {
    let mut sum = 0u64;
    let mut m = n;

    loop {
        let d = m % 10;
        m /= 10;
        sum += d;

        if m == 0 {
            break;
        }
    }

    sum
}

/// Bài 5: Giá trị lớn nhất trong mảng 5 phần tử.
pub fn max_of(arr: [i32; 5]) -> i32 {
    let mut max = arr[0];
    for &i in &arr[1..] {
        if i > max {
            max = i;
        }
    }

    max
}

/// Bài 6: Đếm số bước Collatz để n về 1: n chẵn thì n = n / 2, n lẻ thì n = 3n + 1.
/// Ví dụ collatz_steps(1) = 0, collatz_steps(6) = 8 (6→3→10→5→16→8→4→2→1).
/// Gợi ý: thử viết bằng `loop` + `break giá_trị`.
pub fn collatz_steps(mut n: u64) -> u32 {
    assert!(n > 0, "collatz_steps: n phải >= 1");

    let mut count = 0;

    loop {
        if n == 1 {
            break count; // vòng loop "trả về" count
        }
        if n % 2 == 0 {
            n /= 2;
        } else {
            n = 3 * n + 1;
        }

        count += 1;
    }
}

/// Bài 7: Đảo thứ tự hai phần tử trong tuple.
pub fn swap(pair: (i32, char)) -> (char, i32) {
    (pair.1, pair.0)
}

/// Bài 8: Ước chung lớn nhất theo thuật toán Euclid. Quy ước gcd(0, b) = b.
pub fn gcd(mut a: u64, mut b: u64) -> u64 {
    loop {
        if a == 0 {
            return b;
        }

        if b == 0 {
            return a;
        }

        if a > b {
            a -= b;
        } else {
            b -= a;
        }
    }
}

/// Bài 9: FizzBuzz. Chia hết cho 15 thì trả "FizzBuzz", cho 3 thì "Fizz",
/// cho 5 thì "Buzz", còn lại trả chính số đó dưới dạng chuỗi.
/// Gợi ý: `String::from("Fizz")` và `n.to_string()` (String sẽ học kỹ ở bài 04).
pub fn fizzbuzz(n: u32) -> String {
    if n % 15 == 0 {
        return String::from("FizzBuzz");
    } else if n % 3 == 0 {
        return String::from("Fizz");
    } else if n % 5 == 0 {
        return String::from("Buzz");
    }

    n.to_string()
}

/// Bài 10 (khó hơn): Đếm số bit 1 trong biểu diễn nhị phân của n,
/// không được dùng `n.count_ones()`.
/// Gợi ý: toán tử bit giống C (`& | ^ << >>`), riêng phép NOT bit là `!` chứ không phải `~`.
pub fn count_ones(mut n: u32) -> u32 {
    let mut count = 0;

    while n != 0 {
        n &= n - 1;
        count += 1;
    }

    count
}

// ─────────────────────────────────────────────────────────────────────────────
// Test: `#[cfg(test)]` nghĩa là module này chỉ được compile khi chạy `cargo test`.
// Unit test thường nằm ngay trong cùng file với code, đó là cách làm chuẩn của Rust.
#[cfg(test)]
mod tests {
    use super::*; // dùng mọi thứ của module cha

    fn approx(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn test_celsius_to_fahrenheit() {
        assert!(approx(celsius_to_fahrenheit(0.0), 32.0));
        assert!(approx(celsius_to_fahrenheit(100.0), 212.0));
        assert!(approx(celsius_to_fahrenheit(-40.0), -40.0));
        assert!(approx(celsius_to_fahrenheit(37.0), 98.6));
    }

    #[test]
    fn test_fibonacci() {
        assert_eq!(fibonacci(0), 0);
        assert_eq!(fibonacci(1), 1);
        assert_eq!(fibonacci(2), 1);
        assert_eq!(fibonacci(10), 55);
        assert_eq!(fibonacci(50), 12_586_269_025);
        assert_eq!(fibonacci(93), 12_200_160_415_121_876_738); // số lớn nhất vừa u64
    }

    #[test]
    fn test_is_prime() {
        assert!(!is_prime(0));
        assert!(!is_prime(1));
        assert!(is_prime(2));
        assert!(is_prime(3));
        assert!(!is_prime(4));
        assert!(is_prime(97));
        assert!(!is_prime(91)); // 7 * 13
        assert!(is_prime(7919));
        assert!(is_prime(4_294_967_291)); // số nguyên tố lớn nhất vừa u32. Cẩn thận tràn số ở d * d!
    }

    #[test]
    fn test_sum_of_digits() {
        assert_eq!(sum_of_digits(0), 0);
        assert_eq!(sum_of_digits(7), 7);
        assert_eq!(sum_of_digits(1234), 10);
        assert_eq!(sum_of_digits(9999), 36);
    }

    #[test]
    fn test_max_of() {
        assert_eq!(max_of([1, 5, 3, 2, 4]), 5);
        assert_eq!(max_of([-5, -1, -3, -2, -4]), -1);
        assert_eq!(max_of([7, 7, 7, 7, 7]), 7);
        assert_eq!(max_of([i32::MIN, 0, 0, 0, i32::MAX]), i32::MAX);
    }

    #[test]
    fn test_collatz_steps() {
        assert_eq!(collatz_steps(1), 0);
        assert_eq!(collatz_steps(2), 1);
        assert_eq!(collatz_steps(6), 8);
        assert_eq!(collatz_steps(27), 111);
    }

    #[test]
    fn test_swap() {
        assert_eq!(swap((1, 'a')), ('a', 1));
        assert_eq!(swap((-7, '🦀')), ('🦀', -7));
    }

    #[test]
    fn test_gcd() {
        assert_eq!(gcd(48, 18), 6);
        assert_eq!(gcd(18, 48), 6);
        assert_eq!(gcd(17, 5), 1);
        assert_eq!(gcd(0, 5), 5);
        assert_eq!(gcd(5, 0), 5);
    }

    #[test]
    fn test_fizzbuzz() {
        assert_eq!(fizzbuzz(1), "1");
        assert_eq!(fizzbuzz(3), "Fizz");
        assert_eq!(fizzbuzz(5), "Buzz");
        assert_eq!(fizzbuzz(15), "FizzBuzz");
        assert_eq!(fizzbuzz(98), "98");
    }

    #[test]
    fn test_count_ones() {
        assert_eq!(count_ones(0), 0);
        assert_eq!(count_ones(0b1011), 3);
        assert_eq!(count_ones(1 << 31), 1);
        assert_eq!(count_ones(u32::MAX), 32);
    }
}
