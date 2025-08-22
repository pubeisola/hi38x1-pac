#[doc = "Register `AUDIO_AIAO_BCLK_CNT` reader"]
pub struct R(crate::R<AUDIO_AIAO_BCLK_CNT_SPEC>);
impl core::ops::Deref for R {
    type Target = crate::R<AUDIO_AIAO_BCLK_CNT_SPEC>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl From<crate::R<AUDIO_AIAO_BCLK_CNT_SPEC>> for R {
    #[inline(always)]
    fn from(reader: crate::R<AUDIO_AIAO_BCLK_CNT_SPEC>) -> Self {
        R(reader)
    }
}
#[doc = "Field `bclk_cnt` reader - Debug register."]
pub struct BCLK_CNT_R(crate::FieldReader<u32, u32>);
impl BCLK_CNT_R {
    pub(crate) fn new(bits: u32) -> Self {
        BCLK_CNT_R(crate::FieldReader::new(bits))
    }
}
impl core::ops::Deref for BCLK_CNT_R {
    type Target = crate::FieldReader<u32, u32>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl R {
    #[doc = "Bits 0:31 - Debug register."]
    #[inline(always)]
    pub fn bclk_cnt(&self) -> BCLK_CNT_R {
        BCLK_CNT_R::new((self.bits & 0xffff_ffff) as u32)
    }
}
#[doc = "AUDIO_AIAO_BCLK_CNT is the BCLK_CNT register.\n\nThis register you can [`read`](crate::generic::Reg::read). See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [audio_aiao_bclk_cnt](index.html) module"]
pub struct AUDIO_AIAO_BCLK_CNT_SPEC;
impl crate::RegisterSpec for AUDIO_AIAO_BCLK_CNT_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [audio_aiao_bclk_cnt::R](R) reader structure"]
impl crate::Readable for AUDIO_AIAO_BCLK_CNT_SPEC {
    type Reader = R;
}
#[doc = "`reset()` method sets AUDIO_AIAO_BCLK_CNT to value 0"]
impl crate::Resettable for AUDIO_AIAO_BCLK_CNT_SPEC {
    #[inline(always)]
    fn reset_value() -> Self::Ux {
        0
    }
}
