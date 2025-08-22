#[doc = "Register `TSENSOR_START` writer"]
pub struct W(crate::W<TSENSOR_START_SPEC>);
impl core::ops::Deref for W {
    type Target = crate::W<TSENSOR_START_SPEC>;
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
impl From<crate::W<TSENSOR_START_SPEC>> for W {
    #[inline(always)]
    fn from(writer: crate::W<TSENSOR_START_SPEC>) -> Self {
        W(writer)
    }
}
#[doc = "Temperature code update in automatic mode.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TSENSOR_START_AW {
    #[doc = "1: If TSENSOR_AUTO_STS\\[tsensor_data_auto\\]
is 1, the temperature is valid."]
    START = 1,
}
impl From<TSENSOR_START_AW> for bool {
    #[inline(always)]
    fn from(variant: TSENSOR_START_AW) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `tsensor_start` writer - Temperature code update in automatic mode."]
pub struct TSENSOR_START_W<'a> {
    w: &'a mut W,
}
impl<'a> TSENSOR_START_W<'a> {
    #[doc = r"Writes `variant` to the field"]
    #[inline(always)]
    pub fn variant(self, variant: TSENSOR_START_AW) -> &'a mut W {
        self.bit(variant.into())
    }
    #[doc = "If TSENSOR_AUTO_STS\\[tsensor_data_auto\\]
is 1, the temperature is valid."]
    #[inline(always)]
    pub fn start(self) -> &'a mut W {
        self.variant(TSENSOR_START_AW::START)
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
    #[doc = "Bit 0 - Temperature code update in automatic mode."]
    #[inline(always)]
    pub fn tsensor_start(&mut self) -> TSENSOR_START_W {
        TSENSOR_START_W { w: self }
    }
    #[doc = "Writes raw bits to the register."]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u16) -> &mut Self {
        self.0.bits(bits);
        self
    }
}
#[doc = "TSENSOR_START is the TSensor start register.\n\nThis register you can [`write_with_zero`](crate::generic::Reg::write_with_zero), [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write). See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [tsensor_start](index.html) module"]
pub struct TSENSOR_START_SPEC;
impl crate::RegisterSpec for TSENSOR_START_SPEC {
    type Ux = u16;
}
#[doc = "`write(|w| ..)` method takes [tsensor_start::W](W) writer structure"]
impl crate::Writable for TSENSOR_START_SPEC {
    type Writer = W;
}
#[doc = "`reset()` method sets TSENSOR_START to value 0"]
impl crate::Resettable for TSENSOR_START_SPEC {
    #[inline(always)]
    fn reset_value() -> Self::Ux {
        0
    }
}
