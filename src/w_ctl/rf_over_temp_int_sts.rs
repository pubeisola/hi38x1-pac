#[doc = "Register `RF_OVER_TEMP_INT_STS` reader"]
pub struct R(crate::R<RF_OVER_TEMP_INT_STS_SPEC>);
impl core::ops::Deref for R {
    type Target = crate::R<RF_OVER_TEMP_INT_STS_SPEC>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl From<crate::R<RF_OVER_TEMP_INT_STS_SPEC>> for R {
    #[inline(always)]
    fn from(reader: crate::R<RF_OVER_TEMP_INT_STS_SPEC>) -> Self {
        R(reader)
    }
}
#[doc = "RF overtemperature protection interrupt status.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RF_OVER_TEMP_INT_A {
    #[doc = "0: invalid."]
    INVALID = 0,
    #[doc = "1: valid."]
    VALID = 1,
}
impl From<RF_OVER_TEMP_INT_A> for bool {
    #[inline(always)]
    fn from(variant: RF_OVER_TEMP_INT_A) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `rf_over_temp_int` reader - RF overtemperature protection interrupt status."]
pub struct RF_OVER_TEMP_INT_R(crate::FieldReader<bool, RF_OVER_TEMP_INT_A>);
impl RF_OVER_TEMP_INT_R {
    pub(crate) fn new(bits: bool) -> Self {
        RF_OVER_TEMP_INT_R(crate::FieldReader::new(bits))
    }
    #[doc = r"Get enumerated values variant"]
    #[inline(always)]
    pub fn variant(&self) -> RF_OVER_TEMP_INT_A {
        match self.bits {
            false => RF_OVER_TEMP_INT_A::INVALID,
            true => RF_OVER_TEMP_INT_A::VALID,
        }
    }
    #[doc = "Checks if the value of the field is `INVALID`"]
    #[inline(always)]
    pub fn is_invalid(&self) -> bool {
        **self == RF_OVER_TEMP_INT_A::INVALID
    }
    #[doc = "Checks if the value of the field is `VALID`"]
    #[inline(always)]
    pub fn is_valid(&self) -> bool {
        **self == RF_OVER_TEMP_INT_A::VALID
    }
}
impl core::ops::Deref for RF_OVER_TEMP_INT_R {
    type Target = crate::FieldReader<bool, RF_OVER_TEMP_INT_A>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl R {
    #[doc = "Bit 0 - RF overtemperature protection interrupt status."]
    #[inline(always)]
    pub fn rf_over_temp_int(&self) -> RF_OVER_TEMP_INT_R {
        RF_OVER_TEMP_INT_R::new((self.bits & 0x01) != 0)
    }
}
#[doc = "RF_OVER_TEMP_INT_STS is the RF TEMP overtemperature interrupt register.\n\nThis register you can [`read`](crate::generic::Reg::read). See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [rf_over_temp_int_sts](index.html) module"]
pub struct RF_OVER_TEMP_INT_STS_SPEC;
impl crate::RegisterSpec for RF_OVER_TEMP_INT_STS_SPEC {
    type Ux = u16;
}
#[doc = "`read()` method returns [rf_over_temp_int_sts::R](R) reader structure"]
impl crate::Readable for RF_OVER_TEMP_INT_STS_SPEC {
    type Reader = R;
}
#[doc = "`reset()` method sets RF_OVER_TEMP_INT_STS to value 0"]
impl crate::Resettable for RF_OVER_TEMP_INT_STS_SPEC {
    #[inline(always)]
    fn reset_value() -> Self::Ux {
        0
    }
}
