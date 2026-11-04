#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PhysicalFormat {
    pub min_rate: f64,
    pub max_rate: f64,
    pub channels: u32,
    pub bits: u32,
    pub integer: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Wanted {
    pub sample_rate: u32,
    pub channels: u16,
    pub valid_bits: u16,
}

impl PhysicalFormat {
    fn holds(&self, wanted: Wanted) -> bool {
        let rate = f64::from(wanted.sample_rate);
        self.integer
            && rate >= self.min_rate
            && rate <= self.max_rate
            && self.channels >= u32::from(wanted.channels)
            && self.bits >= u32::from(wanted.valid_bits)
    }
}

pub fn select_physical(formats: &[PhysicalFormat], wanted: Wanted) -> Option<usize> {
    formats
        .iter()
        .enumerate()
        .filter(|(_, format)| format.holds(wanted))
        .min_by_key(|(_, format)| (format.channels != u32::from(wanted.channels), format.bits))
        .map(|(index, _)| index)
}

pub fn is_bit_perfect(format: &PhysicalFormat, wanted: Wanted, exclusive: bool) -> bool {
    exclusive && format.holds(wanted) && format.channels == u32::from(wanted.channels)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn format(rate: f64, channels: u32, bits: u32, integer: bool) -> PhysicalFormat {
        PhysicalFormat {
            min_rate: rate,
            max_rate: rate,
            channels,
            bits,
            integer,
        }
    }

    fn wanted(sample_rate: u32, valid_bits: u16) -> Wanted {
        Wanted {
            sample_rate,
            channels: 2,
            valid_bits,
        }
    }

    #[test]
    fn sixteen_bit_source_plays_in_wider_integer_container() {
        let formats = [format(44_100.0, 2, 24, true), format(44_100.0, 2, 32, true)];
        assert_eq!(select_physical(&formats, wanted(44_100, 16)), Some(0));
        assert!(is_bit_perfect(&formats[0], wanted(44_100, 16), true));
    }

    #[test]
    fn prefers_smallest_container_that_holds_the_source() {
        let formats = [
            format(96_000.0, 2, 32, true),
            format(96_000.0, 2, 16, true),
            format(96_000.0, 2, 24, true),
        ];
        assert_eq!(select_physical(&formats, wanted(96_000, 24)), Some(2));
    }

    #[test]
    fn float_is_never_selected() {
        let formats = [format(96_000.0, 2, 32, false)];
        assert_eq!(select_physical(&formats, wanted(96_000, 24)), None);
        assert!(!is_bit_perfect(&formats[0], wanted(96_000, 24), true));
    }

    #[test]
    fn rate_must_be_inside_range() {
        let ranged = PhysicalFormat {
            min_rate: 44_100.0,
            max_rate: 96_000.0,
            channels: 2,
            bits: 24,
            integer: true,
        };
        assert_eq!(select_physical(&[ranged], wanted(48_000, 24)), Some(0));
        assert_eq!(select_physical(&[ranged], wanted(192_000, 24)), None);
    }

    #[test]
    fn narrower_container_is_refused() {
        let formats = [format(96_000.0, 2, 16, true)];
        assert_eq!(select_physical(&formats, wanted(96_000, 24)), None);
    }

    #[test]
    fn exact_channel_count_is_preferred_and_required_for_bit_perfect() {
        let formats = [format(44_100.0, 8, 16, true), format(44_100.0, 2, 24, true)];
        assert_eq!(select_physical(&formats, wanted(44_100, 16)), Some(1));
        assert!(!is_bit_perfect(&formats[0], wanted(44_100, 16), true));
    }

    #[test]
    fn shared_output_is_never_bit_perfect() {
        let formats = [format(44_100.0, 2, 16, true)];
        assert!(!is_bit_perfect(&formats[0], wanted(44_100, 16), false));
    }
}
