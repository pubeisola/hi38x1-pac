#[doc = "Register `AUDIO_AIAO_TX_FIFO_INT_CLR` reader"]
pub struct R(crate::R<AUDIO_AIAO_TX_FIFO_INT_CLR_SPEC>);
impl core::ops::Deref for R {
    type Target = crate::R<AUDIO_AIAO_TX_FIFO_INT_CLR_SPEC>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl From<crate::R<AUDIO_AIAO_TX_FIFO_INT_CLR_SPEC>> for R {
    #[inline(always)]
    fn from(reader: crate::R<AUDIO_AIAO_TX_FIFO_INT_CLR_SPEC>) -> Self {
        R(reader)
    }
}
#[doc = "Register `AUDIO_AIAO_TX_FIFO_INT_CLR` writer"]
pub struct W(crate::W<AUDIO_AIAO_TX_FIFO_INT_CLR_SPEC>);
impl core::ops::Deref for W {
    type Target = crate::W<AUDIO_AIAO_TX_FIFO_INT_CLR_SPEC>;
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
impl From<crate::W<AUDIO_AIAO_TX_FIFO_INT_CLR_SPEC>> for W {
    #[inline(always)]
    fn from(writer: crate::W<AUDIO_AIAO_TX_FIFO_INT_CLR_SPEC>) -> Self {
        W(writer)
    }
}
#[doc = "TX FIFO underflow interrupt clear.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TX_FIFO_INT_CLR_A {
    #[doc = "0: not cleared."]
    NOT_CLEARED = 0,
    #[doc = "1: cleared."]
    CLEARED = 1,
}
impl From<TX_FIFO_INT_CLR_A> for bool {
    #[inline(always)]
    fn from(variant: TX_FIFO_INT_CLR_A) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `tx_fifo_int_clr` reader - TX FIFO underflow interrupt clear."]
pub struct TX_FIFO_INT_CLR_R(crate::FieldReader<bool, TX_FIFO_INT_CLR_A>);
impl TX_FIFO_INT_CLR_R {
    pub(crate) fn new(bits: bool) -> Self {
        TX_FIFO_INT_CLR_R(crate::FieldReader::new(bits))
    }
    #[doc = r"Get enumerated values variant"]
    #[inline(always)]
    pub fn variant(&self) -> TX_FIFO_INT_CLR_A {
        match self.bits {
            false => TX_FIFO_INT_CLR_A::NOT_CLEARED,
            true => TX_FIFO_INT_CLR_A::CLEARED,
        }
    }
    #[doc = "Checks if the value of the field is `NOT_CLEARED`"]
    #[inline(always)]
    pub fn is_not_cleared(&self) -> bool {
        **self == TX_FIFO_INT_CLR_A::NOT_CLEARED
    }
    #[doc = "Checks if the value of the field is `CLEARED`"]
    #[inline(always)]
    pub fn is_cleared(&self) -> bool {
        **self == TX_FIFO_INT_CLR_A::CLEARED
    }
}
impl core::ops::Deref for TX_FIFO_INT_CLR_R {
    type Target = crate::FieldReader<bool, TX_FIFO_INT_CLR_A>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
#[doc = "Field `tx_fifo_int_clr` writer - TX FIFO underflow interrupt clear."]
pub struct TX_FIFO_INT_CLR_W<'a> {
    w: &'a mut W,
}
impl<'a> TX_FIFO_INT_CLR_W<'a> {
    #[doc = r"Writes `variant` to the field"]
    #[inline(always)]
    pub fn variant(self, variant: TX_FIFO_INT_CLR_A) -> &'a mut W {
        self.bit(variant.into())
    }
    #[doc = "not cleared."]
    #[inline(always)]
    pub fn not_cleared(self) -> &'a mut W {
        self.variant(TX_FIFO_INT_CLR_A::NOT_CLEARED)
    }
    #[doc = "cleared."]
    #[inline(always)]
    pub fn cleared(self) -> &'a mut W {
        self.variant(TX_FIFO_INT_CLR_A::CLEARED)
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
        self.w.bits = (self.w.bits & !(0x01 << 25)) | ((value as u32 & 0x01) << 25);
        self.w
    }
}
impl R {
    #[doc = "Bit 25 - TX FIFO underflow interrupt clear."]
    #[inline(always)]
    pub fn tx_fifo_int_clr(&self) -> TX_FIFO_INT_CLR_R {
        TX_FIFO_INT_CLR_R::new(((self.bits >> 25) & 0x01) != 0)
    }
}
impl W {
    #[doc = "Bit 25 - TX FIFO underflow interrupt clear."]
    #[inline(always)]
    pub fn tx_fifo_int_clr(&mut self) -> TX_FIFO_INT_CLR_W {
        TX_FIFO_INT_CLR_W { w: self }
    }
    #[doc = "Writes raw bits to the register."]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.0.bits(bits);
        self
    }
}
#[doc = "AUDIO_AIAO_TX_FIFO_INT_CLR is the ATX_FIFO interrupt clear register.\n\nThis register you can [`read`](crate::generic::Reg::read), [`write_with_zero`](crate::generic::Reg::write_with_zero), [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`modify`](crate::generic::Reg::modify). See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [audio_aiao_tx_fifo_int_clr](index.html) module"]
pub struct AUDIO_AIAO_TX_FIFO_INT_CLR_SPEC;
impl crate::RegisterSpec for AUDIO_AIAO_TX_FIFO_INT_CLR_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [audio_aiao_tx_fifo_int_clr::R](R) reader structure"]
impl crate::Readable for AUDIO_AIAO_TX_FIFO_INT_CLR_SPEC {
    type Reader = R;
}
#[doc = "`write(|w| ..)` method takes [audio_aiao_tx_fifo_int_clr::W](W) writer structure"]
impl crate::Writable for AUDIO_AIAO_TX_FIFO_INT_CLR_SPEC {
    type Writer = W;
}
#[doc = "`reset()` method sets AUDIO_AIAO_TX_FIFO_INT_CLR to value 0"]
impl crate::Resettable for AUDIO_AIAO_TX_FIFO_INT_CLR_SPEC {
    #[inline(always)]
    fn reset_value() -> Self::Ux {
        0
    }
}
