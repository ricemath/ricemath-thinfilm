//! Conversions shared by generated exact-input C exports.
use super::{Fault, RM_THINFILM_INVALID_INPUT, RM_THINFILM_NO_VALUE, RmRatio, argument_code};
use ricemath_thinfilm::{ExactNumber, Fraction};

pub(super) fn fraction(
    value: RmRatio,
    field: &'static str,
    inputs: &[&str],
    rounded: bool,
) -> Result<Fraction, Fault> {
    let invalid = || {
        Fault::new(
            argument_code(RM_THINFILM_INVALID_INPUT, field, inputs),
            field,
            "zero denominator or integer not representable as double",
        )
    };
    let exact = Fraction::new(i128::from(value.num), i128::from(value.den)).ok_or_else(invalid)?;
    if rounded && exact.denom() == 1 {
        let converted = i64::try_from(exact.numer())
            .ok()
            .and_then(ExactNumber::to_f64)
            .or_else(|| {
                u64::try_from(exact.numer())
                    .ok()
                    .and_then(ExactNumber::to_f64)
            });
        converted.ok_or_else(invalid)?;
    }
    Ok(exact)
}

pub(super) fn output(value: Fraction) -> Result<RmRatio, Fault> {
    let overflow = || {
        Fault::new(
            RM_THINFILM_NO_VALUE,
            "out",
            "exact result does not fit rm_ratio",
        )
    };
    Ok(RmRatio {
        num: i64::try_from(value.numer()).map_err(|_| overflow())?,
        den: i64::try_from(value.denom()).map_err(|_| overflow())?,
    })
}

pub(super) const fn integer(num: i64) -> RmRatio {
    RmRatio { num, den: 1 }
}
