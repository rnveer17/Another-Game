
// ============================================================
// Approach 1: Direct Parity Check
// ============================================================
// Checks if any heap has an odd number of coins.
// Uses any() which stops early when it finds the first odd heap.
// Time: O(n) | Space: O(1)
// ============================================================
pub fn first_wins_parity(heaps: &[u64]) -> bool {
    heaps.iter().any(|&x| x % 2 == 1)
}

// ============================================================
// Approach 2: Bitwise OR of LSBs
// ============================================================
// Computes the OR of the least significant bits.
// If any heap is odd, the result is 1.
// Time: O(n) | Space: O(1)
// ============================================================
pub fn first_wins_bitwise(heaps: &[u64]) -> bool {
    let lsb_or = heaps.iter().fold(0u64, |acc, &x| acc | (x & 1));
    lsb_or == 1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_example() {
        let heaps1 = vec![1, 2, 3];
        assert!(first_wins_parity(&heaps1));
        assert!(first_wins_bitwise(&heaps1));

        let heaps2 = vec![2, 2];
        assert!(!first_wins_parity(&heaps2));
        assert!(!first_wins_bitwise(&heaps2));

        let heaps3 = vec![5, 5, 4, 5];
        assert!(first_wins_parity(&heaps3));
        assert!(first_wins_bitwise(&heaps3));
    }

    #[test]
    fn test_all_even() {
        let heaps = vec![4, 6, 8];
        assert!(!first_wins_parity(&heaps));
        assert!(!first_wins_bitwise(&heaps));
    }

    #[test]
    fn test_single_odd() {
        let heaps = vec![3];
        assert!(first_wins_parity(&heaps));
        assert!(first_wins_bitwise(&heaps));
    }

    #[test]
    fn both_agree() {
        let test_cases = vec![
            vec![1, 2, 3],
            vec![2, 2],
            vec![5, 5, 4, 5],
            vec![4, 6, 8],
            vec![3],
            vec![1, 1, 1],
            vec![2, 4, 6, 8, 10],
        ];
        for heaps in test_cases {
            assert_eq!(first_wins_parity(&heaps), first_wins_bitwise(&heaps));
        }
    }
}