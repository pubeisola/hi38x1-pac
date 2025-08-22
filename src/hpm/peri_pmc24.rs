#[doc = "Register `PERI_PMC24` reader"]
pub struct R(crate::R<PERI_PMC24_SPEC>);
impl core::ops::Deref for R {
    type Target = crate::R<PERI_PMC24_SPEC>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl From<crate::R<PERI_PMC24_SPEC>> for R {
    #[inline(always)]
    fn from(reader: crate::R<PERI_PMC24_SPEC>) -> Self {
        R(reader)
    }
}
#[doc = "Field `hpm0_rcc` reader - RCC code output by the HPM0."]
pub struct HPM0_RCC_R(crate::FieldReader<u8, u8>);
impl HPM0_RCC_R {
    pub(crate) fn new(bits: u8) -> Self {
        HPM0_RCC_R(crate::FieldReader::new(bits))
    }
}
impl core::ops::Deref for HPM0_RCC_R {
    type Target = crate::FieldReader<u8, u8>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
#[doc = "Field `hpm0_pc_record3` reader - Reported value of the HPM0 original code word (last three historical values)."]
pub struct HPM0_PC_RECORD3_R(crate::FieldReader<u16, u16>);
impl HPM0_PC_RECORD3_R {
    pub(crate) fn new(bits: u16) -> Self {
        HPM0_PC_RECORD3_R(crate::FieldReader::new(bits))
    }
}
impl core::ops::Deref for HPM0_PC_RECORD3_R {
    type Target = crate::FieldReader<u16, u16>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
#[doc = "Field `hpm0_pc_record2` reader - Reported value of the HPM0 original code word (last two historical values)."]
pub struct HPM0_PC_RECORD2_R(crate::FieldReader<u16, u16>);
impl HPM0_PC_RECORD2_R {
    pub(crate) fn new(bits: u16) -> Self {
        HPM0_PC_RECORD2_R(crate::FieldReader::new(bits))
    }
}
impl core::ops::Deref for HPM0_PC_RECORD2_R {
    type Target = crate::FieldReader<u16, u16>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl R {
    #[doc = "Bits 24:28 - RCC code output by the HPM0."]
    #[inline(always)]
    pub fn hpm0_rcc(&self) -> HPM0_RCC_R {
        HPM0_RCC_R::new(((self.bits >> 24) & 0x1f) as u8)
    }
    #[doc = "Bits 12:21 - Reported value of the HPM0 original code word (last three historical values)."]
    #[inline(always)]
    pub fn hpm0_pc_record3(&self) -> HPM0_PC_RECORD3_R {
        HPM0_PC_RECORD3_R::new(((self.bits >> 12) & 0x03ff) as u16)
    }
    #[doc = "Bits 0:9 - Reported value of the HPM0 original code word (last two historical values)."]
    #[inline(always)]
    pub fn hpm0_pc_record2(&self) -> HPM0_PC_RECORD2_R {
        HPM0_PC_RECORD2_R::new((self.bits & 0x03ff) as u16)
    }
}
#[doc = "PERI_PMC24 is the HPM0 original code word and RCC code report register.\n\nThis register you can [`read`](crate::generic::Reg::read). See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [peri_pmc24](index.html) module"]
pub struct PERI_PMC24_SPEC;
impl crate::RegisterSpec for PERI_PMC24_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [peri_pmc24::R](R) reader structure"]
impl crate::Readable for PERI_PMC24_SPEC {
    type Reader = R;
}
#[doc = "`reset()` method sets PERI_PMC24 to value 0"]
impl crate::Resettable for PERI_PMC24_SPEC {
    #[inline(always)]
    fn reset_value() -> Self::Ux {
        0
    }
}
