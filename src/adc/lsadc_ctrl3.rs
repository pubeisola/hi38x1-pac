#[doc = "Register `LSADC_CTRL3` writer"]
pub struct W(crate::W<LSADC_CTRL3_SPEC>);
impl core::ops::Deref for W {
    type Target = crate::W<LSADC_CTRL3_SPEC>;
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
impl From<crate::W<LSADC_CTRL3_SPEC>> for W {
    #[inline(always)]
    fn from(writer: crate::W<LSADC_CTRL3_SPEC>) -> Self {
        W(writer)
    }
}
#[doc = "FIFO overflow interrupt clear.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RORIC_AW {
    #[doc = "0: not cleared."]
    NOT_CLEAR = 0,
    #[doc = "1: cleared."]
    CLEAR = 1,
}
impl From<RORIC_AW> for bool {
    #[inline(always)]
    fn from(variant: RORIC_AW) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `roric` writer - FIFO overflow interrupt clear."]
pub struct RORIC_W<'a> {
    w: &'a mut W,
}
impl<'a> RORIC_W<'a> {
    #[doc = r"Writes `variant` to the field"]
    #[inline(always)]
    pub fn variant(self, variant: RORIC_AW) -> &'a mut W {
        self.bit(variant.into())
    }
    #[doc = "not cleared."]
    #[inline(always)]
    pub fn not_clear(self) -> &'a mut W {
        self.variant(RORIC_AW::NOT_CLEAR)
    }
    #[doc = "cleared."]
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
        self.w.bits = (self.w.bits & !(0x01 << 1)) | ((value as u32 & 0x01) << 1);
        self.w
    }
}
impl W {
    #[doc = "Bit 1 - FIFO overflow interrupt clear."]
    #[inline(always)]
    pub fn roric(&mut self) -> RORIC_W {
        RORIC_W { w: self }
    }
    #[doc = "Writes raw bits to the register."]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.0.bits(bits);
        self
    }
}
#[doc = "LSADC_CTRL3 is the ADC interrupt clear register.\n\nThis register you can [`write_with_zero`](crate::generic::Reg::write_with_zero), [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write). See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [lsadc_ctrl3](index.html) module"]
pub struct LSADC_CTRL3_SPEC;
impl crate::RegisterSpec for LSADC_CTRL3_SPEC {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [lsadc_ctrl3::W](W) writer structure"]
impl crate::Writable for LSADC_CTRL3_SPEC {
    type Writer = W;
}
#[doc = "`reset()` method sets LSADC_CTRL3 to value 0"]
impl crate::Resettable for LSADC_CTRL3_SPEC {
    #[inline(always)]
    fn reset_value() -> Self::Ux {
        0
    }
}
