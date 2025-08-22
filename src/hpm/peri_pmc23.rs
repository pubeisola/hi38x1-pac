#[doc = "Register `PERI_PMC23` reader"]
pub struct R(crate::R<PERI_PMC23_SPEC>);
impl core::ops::Deref for R {
    type Target = crate::R<PERI_PMC23_SPEC>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl From<crate::R<PERI_PMC23_SPEC>> for R {
    #[inline(always)]
    fn from(reader: crate::R<PERI_PMC23_SPEC>) -> Self {
        R(reader)
    }
}
#[doc = "Report flag when the HPM0 original code word exceeds the upper threshold.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum HPM0_UP_WARNING_A {
    #[doc = "0: The value does not exceed the upper threshold."]
    NOT_EXCEED = 0,
    #[doc = "1: The value exceeds the upper threshold."]
    EXCEED = 1,
}
impl From<HPM0_UP_WARNING_A> for bool {
    #[inline(always)]
    fn from(variant: HPM0_UP_WARNING_A) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `hpm0_up_warning` reader - Report flag when the HPM0 original code word exceeds the upper threshold."]
pub struct HPM0_UP_WARNING_R(crate::FieldReader<bool, HPM0_UP_WARNING_A>);
impl HPM0_UP_WARNING_R {
    pub(crate) fn new(bits: bool) -> Self {
        HPM0_UP_WARNING_R(crate::FieldReader::new(bits))
    }
    #[doc = r"Get enumerated values variant"]
    #[inline(always)]
    pub fn variant(&self) -> HPM0_UP_WARNING_A {
        match self.bits {
            false => HPM0_UP_WARNING_A::NOT_EXCEED,
            true => HPM0_UP_WARNING_A::EXCEED,
        }
    }
    #[doc = "Checks if the value of the field is `NOT_EXCEED`"]
    #[inline(always)]
    pub fn is_not_exceed(&self) -> bool {
        **self == HPM0_UP_WARNING_A::NOT_EXCEED
    }
    #[doc = "Checks if the value of the field is `EXCEED`"]
    #[inline(always)]
    pub fn is_exceed(&self) -> bool {
        **self == HPM0_UP_WARNING_A::EXCEED
    }
}
impl core::ops::Deref for HPM0_UP_WARNING_R {
    type Target = crate::FieldReader<bool, HPM0_UP_WARNING_A>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
#[doc = "Report flag when the HPM0 original code word is lower than the lower threshold.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum HPM0_LOW_WARNING_A {
    #[doc = "0: The value is not lower than the lower threshold."]
    NOT_LOWER = 0,
    #[doc = "1: The value is lower than the lower threshold."]
    LOWER = 1,
}
impl From<HPM0_LOW_WARNING_A> for bool {
    #[inline(always)]
    fn from(variant: HPM0_LOW_WARNING_A) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `hpm0_low_warning` reader - Report flag when the HPM0 original code word is lower than the lower threshold."]
pub struct HPM0_LOW_WARNING_R(crate::FieldReader<bool, HPM0_LOW_WARNING_A>);
impl HPM0_LOW_WARNING_R {
    pub(crate) fn new(bits: bool) -> Self {
        HPM0_LOW_WARNING_R(crate::FieldReader::new(bits))
    }
    #[doc = r"Get enumerated values variant"]
    #[inline(always)]
    pub fn variant(&self) -> HPM0_LOW_WARNING_A {
        match self.bits {
            false => HPM0_LOW_WARNING_A::NOT_LOWER,
            true => HPM0_LOW_WARNING_A::LOWER,
        }
    }
    #[doc = "Checks if the value of the field is `NOT_LOWER`"]
    #[inline(always)]
    pub fn is_not_lower(&self) -> bool {
        **self == HPM0_LOW_WARNING_A::NOT_LOWER
    }
    #[doc = "Checks if the value of the field is `LOWER`"]
    #[inline(always)]
    pub fn is_lower(&self) -> bool {
        **self == HPM0_LOW_WARNING_A::LOWER
    }
}
impl core::ops::Deref for HPM0_LOW_WARNING_R {
    type Target = crate::FieldReader<bool, HPM0_LOW_WARNING_A>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
#[doc = "Field `hpm0_pc_record1` reader - Reported value of the HPM0 original code word (the last historical value)."]
pub struct HPM0_PC_RECORD1_R(crate::FieldReader<u16, u16>);
impl HPM0_PC_RECORD1_R {
    pub(crate) fn new(bits: u16) -> Self {
        HPM0_PC_RECORD1_R(crate::FieldReader::new(bits))
    }
}
impl core::ops::Deref for HPM0_PC_RECORD1_R {
    type Target = crate::FieldReader<u16, u16>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
#[doc = "HPM0 output validity indicator.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum HPM0_PC_VALID_A {
    #[doc = "0: the last read value of \\[hpm0_pc_record0\\]."]
    LAST_VALUE = 0,
    #[doc = "1:  the current read value of \\[hpm0_pc_record0\\]."]
    CURRENT_VALUE = 1,
}
impl From<HPM0_PC_VALID_A> for bool {
    #[inline(always)]
    fn from(variant: HPM0_PC_VALID_A) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `hpm0_pc_valid` reader - HPM0 output validity indicator."]
pub struct HPM0_PC_VALID_R(crate::FieldReader<bool, HPM0_PC_VALID_A>);
impl HPM0_PC_VALID_R {
    pub(crate) fn new(bits: bool) -> Self {
        HPM0_PC_VALID_R(crate::FieldReader::new(bits))
    }
    #[doc = r"Get enumerated values variant"]
    #[inline(always)]
    pub fn variant(&self) -> HPM0_PC_VALID_A {
        match self.bits {
            false => HPM0_PC_VALID_A::LAST_VALUE,
            true => HPM0_PC_VALID_A::CURRENT_VALUE,
        }
    }
    #[doc = "Checks if the value of the field is `LAST_VALUE`"]
    #[inline(always)]
    pub fn is_last_value(&self) -> bool {
        **self == HPM0_PC_VALID_A::LAST_VALUE
    }
    #[doc = "Checks if the value of the field is `CURRENT_VALUE`"]
    #[inline(always)]
    pub fn is_current_value(&self) -> bool {
        **self == HPM0_PC_VALID_A::CURRENT_VALUE
    }
}
impl core::ops::Deref for HPM0_PC_VALID_R {
    type Target = crate::FieldReader<bool, HPM0_PC_VALID_A>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
#[doc = "Field `hpm0_pc_record0` reader - Reported value of the HPM0 original code word (current value)."]
pub struct HPM0_PC_RECORD0_R(crate::FieldReader<u16, u16>);
impl HPM0_PC_RECORD0_R {
    pub(crate) fn new(bits: u16) -> Self {
        HPM0_PC_RECORD0_R(crate::FieldReader::new(bits))
    }
}
impl core::ops::Deref for HPM0_PC_RECORD0_R {
    type Target = crate::FieldReader<u16, u16>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl R {
    #[doc = "Bit 25 - Report flag when the HPM0 original code word exceeds the upper threshold."]
    #[inline(always)]
    pub fn hpm0_up_warning(&self) -> HPM0_UP_WARNING_R {
        HPM0_UP_WARNING_R::new(((self.bits >> 25) & 0x01) != 0)
    }
    #[doc = "Bit 24 - Report flag when the HPM0 original code word is lower than the lower threshold."]
    #[inline(always)]
    pub fn hpm0_low_warning(&self) -> HPM0_LOW_WARNING_R {
        HPM0_LOW_WARNING_R::new(((self.bits >> 24) & 0x01) != 0)
    }
    #[doc = "Bits 12:21 - Reported value of the HPM0 original code word (the last historical value)."]
    #[inline(always)]
    pub fn hpm0_pc_record1(&self) -> HPM0_PC_RECORD1_R {
        HPM0_PC_RECORD1_R::new(((self.bits >> 12) & 0x03ff) as u16)
    }
    #[doc = "Bit 10 - HPM0 output validity indicator."]
    #[inline(always)]
    pub fn hpm0_pc_valid(&self) -> HPM0_PC_VALID_R {
        HPM0_PC_VALID_R::new(((self.bits >> 10) & 0x01) != 0)
    }
    #[doc = "Bits 0:9 - Reported value of the HPM0 original code word (current value)."]
    #[inline(always)]
    pub fn hpm0_pc_record0(&self) -> HPM0_PC_RECORD0_R {
        HPM0_PC_RECORD0_R::new((self.bits & 0x03ff) as u16)
    }
}
#[doc = "PERI_PMC23 is the HPM0 original code word and alarm information register.\n\nThis register you can [`read`](crate::generic::Reg::read). See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [peri_pmc23](index.html) module"]
pub struct PERI_PMC23_SPEC;
impl crate::RegisterSpec for PERI_PMC23_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [peri_pmc23::R](R) reader structure"]
impl crate::Readable for PERI_PMC23_SPEC {
    type Reader = R;
}
#[doc = "`reset()` method sets PERI_PMC23 to value 0x0a"]
impl crate::Resettable for PERI_PMC23_SPEC {
    #[inline(always)]
    fn reset_value() -> Self::Ux {
        0x0a
    }
}
