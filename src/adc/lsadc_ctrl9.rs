#[doc = "Register `LSADC_CTRL9` reader"]
pub struct R(crate::R<LSADC_CTRL9_SPEC>);
impl core::ops::Deref for R {
    type Target = crate::R<LSADC_CTRL9_SPEC>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl From<crate::R<LSADC_CTRL9_SPEC>> for R {
    #[inline(always)]
    fn from(reader: crate::R<LSADC_CTRL9_SPEC>) -> Self {
        R(reader)
    }
}
#[doc = "Field `dr` reader - Reads ADC data."]
pub struct DR_R(crate::FieldReader<u16, u16>);
impl DR_R {
    pub(crate) fn new(bits: u16) -> Self {
        DR_R(crate::FieldReader::new(bits))
    }
}
impl core::ops::Deref for DR_R {
    type Target = crate::FieldReader<u16, u16>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl R {
    #[doc = "Bits 0:14 - Reads ADC data."]
    #[inline(always)]
    pub fn dr(&self) -> DR_R {
        DR_R::new((self.bits & 0x7fff) as u16)
    }
}
#[doc = "LSADC_CTRL9 is the ADC FIFO read data control register.\n\nThis register you can [`read`](crate::generic::Reg::read). See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [lsadc_ctrl9](index.html) module"]
pub struct LSADC_CTRL9_SPEC;
impl crate::RegisterSpec for LSADC_CTRL9_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [lsadc_ctrl9::R](R) reader structure"]
impl crate::Readable for LSADC_CTRL9_SPEC {
    type Reader = R;
}
#[doc = "`reset()` method sets LSADC_CTRL9 to value 0"]
impl crate::Resettable for LSADC_CTRL9_SPEC {
    #[inline(always)]
    fn reset_value() -> Self::Ux {
        0
    }
}
