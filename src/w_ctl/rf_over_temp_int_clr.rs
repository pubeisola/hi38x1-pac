#[doc = "Register `RF_OVER_TEMP_INT_CLR` writer"]
pub struct W(crate::W<RF_OVER_TEMP_INT_CLR_SPEC>);
impl core::ops::Deref for W {
    type Target = crate::W<RF_OVER_TEMP_INT_CLR_SPEC>;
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
impl From<crate::W<RF_OVER_TEMP_INT_CLR_SPEC>> for W {
    #[inline(always)]
    fn from(writer: crate::W<RF_OVER_TEMP_INT_CLR_SPEC>) -> Self {
        W(writer)
    }
}
#[doc = "RF overtemperature protection interrupt clear signal.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RF_OVER_TEMP_INT_CLR_AW {
    #[doc = "1: interrupt cleared."]
    CLEAR = 1,
}
impl From<RF_OVER_TEMP_INT_CLR_AW> for bool {
    #[inline(always)]
    fn from(variant: RF_OVER_TEMP_INT_CLR_AW) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `rf_over_temp_int_clr` writer - RF overtemperature protection interrupt clear signal."]
pub struct RF_OVER_TEMP_INT_CLR_W<'a> {
    w: &'a mut W,
}
impl<'a> RF_OVER_TEMP_INT_CLR_W<'a> {
    #[doc = r"Writes `variant` to the field"]
    #[inline(always)]
    pub fn variant(self, variant: RF_OVER_TEMP_INT_CLR_AW) -> &'a mut W {
        self.bit(variant.into())
    }
    #[doc = "interrupt cleared."]
    #[inline(always)]
    pub fn clear(self) -> &'a mut W {
        self.variant(RF_OVER_TEMP_INT_CLR_AW::CLEAR)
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
    #[doc = "Bit 0 - RF overtemperature protection interrupt clear signal."]
    #[inline(always)]
    pub fn rf_over_temp_int_clr(&mut self) -> RF_OVER_TEMP_INT_CLR_W {
        RF_OVER_TEMP_INT_CLR_W { w: self }
    }
    #[doc = "Writes raw bits to the register."]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u16) -> &mut Self {
        self.0.bits(bits);
        self
    }
}
#[doc = "RF_OVER_TEMP_INT_CLR is the RF TEMP overtemperature interrupt clear register.\n\nThis register you can [`write_with_zero`](crate::generic::Reg::write_with_zero), [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write). See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [rf_over_temp_int_clr](index.html) module"]
pub struct RF_OVER_TEMP_INT_CLR_SPEC;
impl crate::RegisterSpec for RF_OVER_TEMP_INT_CLR_SPEC {
    type Ux = u16;
}
#[doc = "`write(|w| ..)` method takes [rf_over_temp_int_clr::W](W) writer structure"]
impl crate::Writable for RF_OVER_TEMP_INT_CLR_SPEC {
    type Writer = W;
}
#[doc = "`reset()` method sets RF_OVER_TEMP_INT_CLR to value 0"]
impl crate::Resettable for RF_OVER_TEMP_INT_CLR_SPEC {
    #[inline(always)]
    fn reset_value() -> Self::Ux {
        0
    }
}
