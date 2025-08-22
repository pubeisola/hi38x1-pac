#[doc = "Register `LSADC_CTRL8` writer"]
pub struct W(crate::W<LSADC_CTRL8_SPEC>);
impl core::ops::Deref for W {
    type Target = crate::W<LSADC_CTRL8_SPEC>;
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
impl From<crate::W<LSADC_CTRL8_SPEC>> for W {
    #[inline(always)]
    fn from(writer: crate::W<LSADC_CTRL8_SPEC>) -> Self {
        W(writer)
    }
}
#[doc = "Stops auto scanning.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LSADC_STOP_AW {
    #[doc = "0: invalid."]
    INVALID = 0,
    #[doc = "1: Disables the scanning function of the LSADC."]
    STOP = 1,
}
impl From<LSADC_STOP_AW> for bool {
    #[inline(always)]
    fn from(variant: LSADC_STOP_AW) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `lsadc_stop` writer - Stops auto scanning."]
pub struct LSADC_STOP_W<'a> {
    w: &'a mut W,
}
impl<'a> LSADC_STOP_W<'a> {
    #[doc = r"Writes `variant` to the field"]
    #[inline(always)]
    pub fn variant(self, variant: LSADC_STOP_AW) -> &'a mut W {
        self.bit(variant.into())
    }
    #[doc = "invalid."]
    #[inline(always)]
    pub fn invalid(self) -> &'a mut W {
        self.variant(LSADC_STOP_AW::INVALID)
    }
    #[doc = "Disables the scanning function of the LSADC."]
    #[inline(always)]
    pub fn stop(self) -> &'a mut W {
        self.variant(LSADC_STOP_AW::STOP)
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
    #[doc = "Bit 0 - Stops auto scanning."]
    #[inline(always)]
    pub fn lsadc_stop(&mut self) -> LSADC_STOP_W {
        LSADC_STOP_W { w: self }
    }
    #[doc = "Writes raw bits to the register."]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.0.bits(bits);
        self
    }
}
#[doc = "LSADC_CTRL8 is the ADC stop scanning control register.\n\nThis register you can [`write_with_zero`](crate::generic::Reg::write_with_zero), [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write). See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [lsadc_ctrl8](index.html) module"]
pub struct LSADC_CTRL8_SPEC;
impl crate::RegisterSpec for LSADC_CTRL8_SPEC {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [lsadc_ctrl8::W](W) writer structure"]
impl crate::Writable for LSADC_CTRL8_SPEC {
    type Writer = W;
}
#[doc = "`reset()` method sets LSADC_CTRL8 to value 0"]
impl crate::Resettable for LSADC_CTRL8_SPEC {
    #[inline(always)]
    fn reset_value() -> Self::Ux {
        0
    }
}
