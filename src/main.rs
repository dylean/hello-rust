fn gcd(a: u64, b: u64) -> u64 {
    if b == 0 { a } else { gcd(b, a % b) }
}

fn main() {
    println!("Hello, world!");

    // 示例：计算 48 和 18 的最大公约数
    let a = 48;
    let b = 18;
    let result = gcd(a, b);
    println!("gcd({}, {}) = {}", a, b, result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_gcd_basic() {
        assert_eq!(gcd(48, 18), 6);
    }

    #[test]
    fn test_gcd_coprime() {
        // 互质数，最大公约数为1
        assert_eq!(gcd(17, 19), 1);
    }

    #[test]
    fn test_gcd_same_numbers() {
        // 相同的数，最大公约数为自身
        assert_eq!(gcd(42, 42), 42);
    }

    #[test]
    fn test_gcd_one_is_multiple() {
        // 一个数是另一个数的倍数
        assert_eq!(gcd(100, 25), 25);
    }

    #[test]
    fn test_gcd_with_zero() {
        // 其中一个数为0
        assert_eq!(gcd(42, 0), 42);
        assert_eq!(gcd(0, 42), 42);
    }

    #[test]
    fn test_gcd_large_numbers() {
        // 测试较大的数
        assert_eq!(gcd(1071, 462), 21);
    }

    #[test]
    fn test_gcd_order_independence() {
        // 验证参数顺序不影响结果
        assert_eq!(gcd(48, 18), gcd(18, 48));
    }
}
