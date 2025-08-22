#[doc = "Register `LSADC_CTRL7` writer"]
pub struct W(crate::W<LSADC_CTRL7_SPEC>);
impl core::ops::Deref for W {
    type Target = crate::W<LSADC_CTRL7_SPEC>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl core::ops::DerefMut for W {
    #[inline(always)]
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}
impl From<crate::W<LSADC_CTRL7_SPEC>> for W {
    #[inline(always)]
    fn from(writer: crate::W<LSADC_CTRL7_SPEC>) -> Self {
        W(writer)
    }
}
#[doc = "Masked RX FIFO interrupt status.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LSADC_START_AW {
    #[doc = "0: invalid."]
    INVALID = 0,
    #[doc = "1: Start LSADC."]
    START = 1,
}
impl From<LSADC_START_AW> for bool {
    #[inline(always)]
    fn from(variant: LSADC_START_AW) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `lsadc_start` writer - Masked RX FIFO interrupt status."]
pub struct LSADC_START_W<'a> {
    w: &'a mut W,
}
impl<'a> LSADC_START_W<'a> {
    #[doc = r"Writes `variant` to the field"]
    #[inline(always)]
    pub fn variant(self, variant: LSADC_START_AW) -> &'a mut W {
        self.bit(variant.into())
    }
    #[doc = "invalid."]
    #[inline(always)]
    pub fn invalid(self) -> &'a mut W {
        self.variant(LSADC_START_AW::INVALID)
    }
    #[doc = "Start LSADC."]
    #[inline(always)]
    pub fn start(self) -> &'a mut W {
        self.variant(LSADC_START_AW::START)
    }
    #[doc = r"Sets the field bit"]
    #[inline(always)]
    pub fn set_bit(self) -> &'a mut W {
        self.bit(true)
    }
    #[doc = r"Clears the field bit"]
    #[inline(always)]
    pub fn clear_bit(self) -> &'a mut W {
        self.bit(false)
    }
    #[doc = r"Writes raw bits to the field"]
    #[inline(always)]
    pub fn bit(self, value: bool) -> &'a mut W {
        self.w.bits = (self.w.bits & !0x01) | (value as u32 & 0x01);
        self.w
    }
}
impl W {
    #[doc = "Bit 0 - Masked RX FIFO interrupt status."]
    #[inline(always)]
    pub fn lsadc_start(&mut self) -> LSADC_START_W {
        LSADC_START_W { w: self }
    }
    #[doc = "Writes raw bits to the register."]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.0.bits(bits);
        self
    }
}
#[doc = "LSADC_CTRL7 is the ADC start scanning control register.\n\nThis register you can [`write_with_zero`](crate::generic::Reg::write_with_zero), [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write). See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [lsadc_ctrl7](index.html) module"]
pub struct LSADC_CTRL7_SPEC;
impl crate::RegisterSpec for LSADC_CTRL7_SPEC {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [lsadc_ctrl7::W](W) writer structure"]
impl crate::Writable for LSADC_CTRL7_SPEC {
    type Writer = W;
}
#[doc = "`reset()` method sets LSADC_CTRL7 to value 0"]
impl crate::Resettable for LSADC_CTRL7_SPEC {
    #[inline(always)]
    fn reset_value() -> Self::Ux {
        0
    }
}
