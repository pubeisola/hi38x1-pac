#[doc = "Register `LSADC_CTRL5` reader"]
pub struct R(crate::R<LSADC_CTRL5_SPEC>);
impl core::ops::Deref for R {
    type Target = crate::R<LSADC_CTRL5_SPEC>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl From<crate::R<LSADC_CTRL5_SPEC>> for R {
    #[inline(always)]
    fn from(reader: crate::R<LSADC_CTRL5_SPEC>) -> Self {
        R(reader)
    }
}
#[doc = "Raw RX FIFO interrupt status.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RXRIS_A {
    #[doc = "0: No interrupt is generated."]
    NO_INTERRUPT = 0,
    #[doc = "1: The interrupt is generated."]
    HAS_INTERRUPT = 1,
}
impl From<RXRIS_A> for bool {
    #[inline(always)]
    fn from(variant: RXRIS_A) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `rxris` reader - Raw RX FIFO interrupt status."]
pub struct RXRIS_R(crate::FieldReader<bool, RXRIS_A>);
impl RXRIS_R {
    pub(crate) fn new(bits: bool) -> Self {
        RXRIS_R(crate::FieldReader::new(bits))
    }
    #[doc = r"Get enumerated values variant"]
    #[inline(always)]
    pub fn variant(&self) -> RXRIS_A {
        match self.bits {
            false => RXRIS_A::NO_INTERRUPT,
            true => RXRIS_A::HAS_INTERRUPT,
        }
    }
    #[doc = "Checks if the value of the field is `NO_INTERRUPT`"]
    #[inline(always)]
    pub fn is_no_interrupt(&self) -> bool {
        **self == RXRIS_A::NO_INTERRUPT
    }
    #[doc = "Checks if the value of the field is `HAS_INTERRUPT`"]
    #[inline(always)]
    pub fn is_has_interrupt(&self) -> bool {
        **self == RXRIS_A::HAS_INTERRUPT
    }
}
impl core::ops::Deref for RXRIS_R {
    type Target = crate::FieldReader<bool, RXRIS_A>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
#[doc = "Raw RX overflow interrupt.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RORRIS_A {
    #[doc = "0: No interrupt is generated."]
    NO_INTERRUPT = 0,
    #[doc = "1: The interrupt is generated."]
    HAS_INTERRUPT = 1,
}
impl From<RORRIS_A> for bool {
    #[inline(always)]
    fn from(variant: RORRIS_A) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `rorris` reader - Raw RX overflow interrupt."]
pub struct RORRIS_R(crate::FieldReader<bool, RORRIS_A>);
impl RORRIS_R {
    pub(crate) fn new(bits: bool) -> Self {
        RORRIS_R(crate::FieldReader::new(bits))
    }
    #[doc = r"Get enumerated values variant"]
    #[inline(always)]
    pub fn variant(&self) -> RORRIS_A {
        match self.bits {
            false => RORRIS_A::NO_INTERRUPT,
            true => RORRIS_A::HAS_INTERRUPT,
        }
    }
    #[doc = "Checks if the value of the field is `NO_INTERRUPT`"]
    #[inline(always)]
    pub fn is_no_interrupt(&self) -> bool {
        **self == RORRIS_A::NO_INTERRUPT
    }
    #[doc = "Checks if the value of the field is `HAS_INTERRUPT`"]
    #[inline(always)]
    pub fn is_has_interrupt(&self) -> bool {
        **self == RORRIS_A::HAS_INTERRUPT
    }
}
impl core::ops::Deref for RORRIS_R {
    type Target = crate::FieldReader<bool, RORRIS_A>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl R {
    #[doc = "Bit 1 - Raw RX FIFO interrupt status."]
    #[inline(always)]
    pub fn rxris(&self) -> RXRIS_R {
        RXRIS_R::new(((self.bits >> 1) & 0x01) != 0)
    }
    #[doc = "Bit 0 - Raw RX overflow interrupt."]
    #[inline(always)]
    pub fn rorris(&self) -> RORRIS_R {
        RORRIS_R::new((self.bits & 0x01) != 0)
    }
}
#[doc = "LSADC_CTRL5 is the ADC raw interrupt status register.\n\nThis register you can [`read`](crate::generic::Reg::read). See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [lsadc_ctrl5](index.html) module"]
pub struct LSADC_CTRL5_SPEC;
impl crate::RegisterSpec for LSADC_CTRL5_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [lsadc_ctrl5::R](R) reader structure"]
impl crate::Readable for LSADC_CTRL5_SPEC {
    type Reader = R;
}
#[doc = "`reset()` method sets LSADC_CTRL5 to value 0"]
impl crate::Resettable for LSADC_CTRL5_SPEC {
    #[inline(always)]
    fn reset_value() -> Self::Ux {
        0
    }
}
