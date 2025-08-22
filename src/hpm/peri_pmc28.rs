#[doc = "Register `PERI_PMC28` reader"]
pub struct R(crate::R<PERI_PMC28_SPEC>);
impl core::ops::Deref for R {
    type Target = crate::R<PERI_PMC28_SPEC>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl From<crate::R<PERI_PMC28_SPEC>> for R {
    #[inline(always)]
    fn from(reader: crate::R<PERI_PMC28_SPEC>) -> Self {
        R(reader)
    }
}
#[doc = "Field `hpm1_rcc` reader - RCC code output by HPM1."]
pub struct HPM1_RCC_R(crate::FieldReader<u8, u8>);
impl HPM1_RCC_R {
    pub(crate) fn new(bits: u8) -> Self {
        HPM1_RCC_R(crate::FieldReader::new(bits))
    }
}
impl core::ops::Deref for HPM1_RCC_R {
    type Target = crate::FieldReader<u8, u8>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
#[doc = "Field `hpm1_pc_record3` reader - Reported value of the HPM1 original code word (last three historical values)."]
pub struct HPM1_PC_RECORD3_R(crate::FieldReader<u16, u16>);
impl HPM1_PC_RECORD3_R {
    pub(crate) fn new(bits: u16) -> Self {
        HPM1_PC_RECORD3_R(crate::FieldReader::new(bits))
    }
}
impl core::ops::Deref for HPM1_PC_RECORD3_R {
    type Target = crate::FieldReader<u16, u16>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
#[doc = "Field `hpm1_pc_record2` reader - Reported value of the HPM1 original code word (last two historical values)."]
pub struct HPM1_PC_RECORD2_R(crate::FieldReader<u16, u16>);
impl HPM1_PC_RECORD2_R {
    pub(crate) fn new(bits: u16) -> Self {
        HPM1_PC_RECORD2_R(crate::FieldReader::new(bits))
    }
}
impl core::ops::Deref for HPM1_PC_RECORD2_R {
    type Target = crate::FieldReader<u16, u16>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl R {
    #[doc = "Bits 24:28 - RCC code output by HPM1."]
    #[inline(always)]
    pub fn hpm1_rcc(&self) -> HPM1_RCC_R {
        HPM1_RCC_R::new(((self.bits >> 24) & 0x1f) as u8)
    }
    #[doc = "Bits 12:21 - Reported value of the HPM1 original code word (last three historical values)."]
    #[inline(always)]
    pub fn hpm1_pc_record3(&self) -> HPM1_PC_RECORD3_R {
        HPM1_PC_RECORD3_R::new(((self.bits >> 12) & 0x03ff) as u16)
    }
    #[doc = "Bits 0:9 - Reported value of the HPM1 original code word (last two historical values)."]
    #[inline(always)]
    pub fn hpm1_pc_record2(&self) -> HPM1_PC_RECORD2_R {
        HPM1_PC_RECORD2_R::new((self.bits & 0x03ff) as u16)
    }
}
#[doc = "PERI_PMC28 is the HPM1 original code word and RCC code report register.\n\nThis register you can [`read`](crate::generic::Reg::read). See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [peri_pmc28](index.html) module"]
pub struct PERI_PMC28_SPEC;
impl crate::RegisterSpec for PERI_PMC28_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [peri_pmc28::R](R) reader structure"]
impl crate::Readable for PERI_PMC28_SPEC {
    type Reader = R;
}
#[doc = "`reset()` method sets PERI_PMC28 to value 0"]
impl crate::Resettable for PERI_PMC28_SPEC {
    #[inline(always)]
    fn reset_value() -> Self::Ux {
        0
    }
}
