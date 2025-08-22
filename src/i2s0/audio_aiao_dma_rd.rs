#[doc = "Register `AUDIO_AIAO_DMA_RD` reader"]
pub struct R(crate::R<AUDIO_AIAO_DMA_RD_SPEC>);
impl core::ops::Deref for R {
    type Target = crate::R<AUDIO_AIAO_DMA_RD_SPEC>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl From<crate::R<AUDIO_AIAO_DMA_RD_SPEC>> for R {
    #[inline(always)]
    fn from(reader: crate::R<AUDIO_AIAO_DMA_RD_SPEC>) -> Self {
        R(reader)
    }
}
#[doc = "Field `dma_rd_addr` reader - The DMA reads data from the AIAO through this address."]
pub struct DMA_RD_ADDR_R(crate::FieldReader<u32, u32>);
impl DMA_RD_ADDR_R {
    pub(crate) fn new(bits: u32) -> Self {
        DMA_RD_ADDR_R(crate::FieldReader::new(bits))
    }
}
impl core::ops::Deref for DMA_RD_ADDR_R {
    type Target = crate::FieldReader<u32, u32>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl R {
    #[doc = "Bits 0:31 - The DMA reads data from the AIAO through this address."]
    #[inline(always)]
    pub fn dma_rd_addr(&self) -> DMA_RD_ADDR_R {
        DMA_RD_ADDR_R::new((self.bits & 0xffff_ffff) as u32)
    }
}
#[doc = "AUDIO_AIAO_DMA_RD is the DMA read address register.\n\nThis register you can [`read`](crate::generic::Reg::read). See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [audio_aiao_dma_rd](index.html) module"]
pub struct AUDIO_AIAO_DMA_RD_SPEC;
impl crate::RegisterSpec for AUDIO_AIAO_DMA_RD_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [audio_aiao_dma_rd::R](R) reader structure"]
impl crate::Readable for AUDIO_AIAO_DMA_RD_SPEC {
    type Reader = R;
}
#[doc = "`reset()` method sets AUDIO_AIAO_DMA_RD to value 0"]
impl crate::Resettable for AUDIO_AIAO_DMA_RD_SPEC {
    #[inline(always)]
    fn reset_value() -> Self::Ux {
        0
    }
}
