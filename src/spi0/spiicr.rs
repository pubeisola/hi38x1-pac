#[doc = "Register `SPIICR` writer"]
pub struct W(crate::W<SPIICR_SPEC>);
impl core::ops::Deref for W {
    type Target = crate::W<SPIICR_SPEC>;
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
impl From<crate::W<SPIICR_SPEC>> for W {
    #[inline(always)]
    fn from(writer: crate::W<SPIICR_SPEC>) -> Self {
        W(writer)
    }
}
#[doc = "RX timeout interrupt clear.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RTIC_AW {
    #[doc = "1: Writing 1 clears the interrupt."]
    CLEAR = 1,
}
impl From<RTIC_AW> for bool {
    #[inline(always)]
    fn from(variant: RTIC_AW) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `rtic` writer - RX timeout interrupt clear."]
pub struct RTIC_W<'a> {
    w: &'a mut W,
}
impl<'a> RTIC_W<'a> {
    #[doc = r"Writes `variant` to the field"]
    #[inline(always)]
    pub fn variant(self, variant: RTIC_AW) -> &'a mut W {
        self.bit(variant.into())
    }
    #[doc = "Writing 1 clears the interrupt."]
    #[inline(always)]
    pub fn clear(self) -> &'a mut W {
        self.variant(RTIC_AW::CLEAR)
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
        self.w.bits = (self.w.bits & !(0x01 << 1)) | ((value as u16 & 0x01) << 1);
        self.w
    }
}
#[doc = "RX overflow interrupt clear.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RORIC_AW {
    #[doc = "1: interrupt cleared."]
    CLEAR = 1,
}
impl From<RORIC_AW> for bool {
    #[inline(always)]
    fn from(variant: RORIC_AW) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `roric` writer - RX overflow interrupt clear."]
pub struct RORIC_W<'a> {
    w: &'a mut W,
}
impl<'a> RORIC_W<'a> {
    #[doc = r"Writes `variant` to the field"]
    #[inline(always)]
    pub fn variant(self, variant: RORIC_AW) -> &'a mut W {
        self.bit(variant.into())
    }
    #[doc = "interrupt cleared."]
    #[inline(always)]
    pub fn clear(self) -> &'a mut W {
        self.variant(RORIC_AW::CLEAR)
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
        self.w.bits = (self.w.bits & !0x01) | (value as u16 & 0x01);
        self.w
    }
}
impl W {
    #[doc = "Bit 1 - RX timeout interrupt clear."]
    #[inline(always)]
    pub fn rtic(&mut self) -> RTIC_W {
        RTIC_W { w: self }
    }
    #[doc = "Bit 0 - RX overflow interrupt clear."]
    #[inline(always)]
    pub fn roric(&mut self) -> RORIC_W {
        RORIC_W { w: self }
    }
    #[doc = "Writes raw bits to the register."]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u16) -> &mut Self {
        self.0.bits(bits);
        self
    }
}
#[doc = "SPIICR is the SPI interrupt clear register.\n\nThis register you can [`write_with_zero`](crate::generic::Reg::write_with_zero), [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write). See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [spiicr](index.html) module"]
pub struct SPIICR_SPEC;
impl crate::RegisterSpec for SPIICR_SPEC {
    type Ux = u16;
}
#[doc = "`write(|w| ..)` method takes [spiicr::W](W) writer structure"]
impl crate::Writable for SPIICR_SPEC {
    type Writer = W;
}
#[doc = "`reset()` method sets SPIICR to value 0"]
impl crate::Resettable for SPIICR_SPEC {
    #[inline(always)]
    fn reset_value() -> Self::Ux {
        0
    }
}
