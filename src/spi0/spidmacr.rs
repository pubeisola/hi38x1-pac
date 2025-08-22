#[doc = "Register `SPIDMACR` reader"]
pub struct R(crate::R<SPIDMACR_SPEC>);
impl core::ops::Deref for R {
    type Target = crate::R<SPIDMACR_SPEC>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl From<crate::R<SPIDMACR_SPEC>> for R {
    #[inline(always)]
    fn from(reader: crate::R<SPIDMACR_SPEC>) -> Self {
        R(reader)
    }
}
#[doc = "Register `SPIDMACR` writer"]
pub struct W(crate::W<SPIDMACR_SPEC>);
impl core::ops::Deref for W {
    type Target = crate::W<SPIDMACR_SPEC>;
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
impl From<crate::W<SPIDMACR_SPEC>> for W {
    #[inline(always)]
    fn from(writer: crate::W<SPIDMACR_SPEC>) -> Self {
        W(writer)
    }
}
#[doc = "SPI DMA TX enable.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DMATXEN_A {
    #[doc = "0: disabled."]
    DISABLED = 0,
    #[doc = "1: enabled."]
    ENABLED = 1,
}
impl From<DMATXEN_A> for bool {
    #[inline(always)]
    fn from(variant: DMATXEN_A) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `dmatxen` reader - SPI DMA TX enable."]
pub struct DMATXEN_R(crate::FieldReader<bool, DMATXEN_A>);
impl DMATXEN_R {
    pub(crate) fn new(bits: bool) -> Self {
        DMATXEN_R(crate::FieldReader::new(bits))
    }
    #[doc = r"Get enumerated values variant"]
    #[inline(always)]
    pub fn variant(&self) -> DMATXEN_A {
        match self.bits {
            false => DMATXEN_A::DISABLED,
            true => DMATXEN_A::ENABLED,
        }
    }
    #[doc = "Checks if the value of the field is `DISABLED`"]
    #[inline(always)]
    pub fn is_disabled(&self) -> bool {
        **self == DMATXEN_A::DISABLED
    }
    #[doc = "Checks if the value of the field is `ENABLED`"]
    #[inline(always)]
    pub fn is_enabled(&self) -> bool {
        **self == DMATXEN_A::ENABLED
    }
}
impl core::ops::Deref for DMATXEN_R {
    type Target = crate::FieldReader<bool, DMATXEN_A>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
#[doc = "Field `dmatxen` writer - SPI DMA TX enable."]
pub struct DMATXEN_W<'a> {
    w: &'a mut W,
}
impl<'a> DMATXEN_W<'a> {
    #[doc = r"Writes `variant` to the field"]
    #[inline(always)]
    pub fn variant(self, variant: DMATXEN_A) -> &'a mut W {
        self.bit(variant.into())
    }
    #[doc = "disabled."]
    #[inline(always)]
    pub fn disabled(self) -> &'a mut W {
        self.variant(DMATXEN_A::DISABLED)
    }
    #[doc = "enabled."]
    #[inline(always)]
    pub fn enabled(self) -> &'a mut W {
        self.variant(DMATXEN_A::ENABLED)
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
#[doc = "SPI DMA RX enable.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DMARXEN_A {
    #[doc = "0: disabled."]
    DISABLED = 0,
    #[doc = "1: enabled."]
    ENABLED = 1,
}
impl From<DMARXEN_A> for bool {
    #[inline(always)]
    fn from(variant: DMARXEN_A) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `dmarxen` reader - SPI DMA RX enable."]
pub struct DMARXEN_R(crate::FieldReader<bool, DMARXEN_A>);
impl DMARXEN_R {
    pub(crate) fn new(bits: bool) -> Self {
        DMARXEN_R(crate::FieldReader::new(bits))
    }
    #[doc = r"Get enumerated values variant"]
    #[inline(always)]
    pub fn variant(&self) -> DMARXEN_A {
        match self.bits {
            false => DMARXEN_A::DISABLED,
            true => DMARXEN_A::ENABLED,
        }
    }
    #[doc = "Checks if the value of the field is `DISABLED`"]
    #[inline(always)]
    pub fn is_disabled(&self) -> bool {
        **self == DMARXEN_A::DISABLED
    }
    #[doc = "Checks if the value of the field is `ENABLED`"]
    #[inline(always)]
    pub fn is_enabled(&self) -> bool {
        **self == DMARXEN_A::ENABLED
    }
}
impl core::ops::Deref for DMARXEN_R {
    type Target = crate::FieldReader<bool, DMARXEN_A>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
#[doc = "Field `dmarxen` writer - SPI DMA RX enable."]
pub struct DMARXEN_W<'a> {
    w: &'a mut W,
}
impl<'a> DMARXEN_W<'a> {
    #[doc = r"Writes `variant` to the field"]
    #[inline(always)]
    pub fn variant(self, variant: DMARXEN_A) -> &'a mut W {
        self.bit(variant.into())
    }
    #[doc = "disabled."]
    #[inline(always)]
    pub fn disabled(self) -> &'a mut W {
        self.variant(DMARXEN_A::DISABLED)
    }
    #[doc = "enabled."]
    #[inline(always)]
    pub fn enabled(self) -> &'a mut W {
        self.variant(DMARXEN_A::ENABLED)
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
impl R {
    #[doc = "Bit 1 - SPI DMA TX enable."]
    #[inline(always)]
    pub fn dmatxen(&self) -> DMATXEN_R {
        DMATXEN_R::new(((self.bits >> 1) & 0x01) != 0)
    }
    #[doc = "Bit 0 - SPI DMA RX enable."]
    #[inline(always)]
    pub fn dmarxen(&self) -> DMARXEN_R {
        DMARXEN_R::new((self.bits & 0x01) != 0)
    }
}
impl W {
    #[doc = "Bit 1 - SPI DMA TX enable."]
    #[inline(always)]
    pub fn dmatxen(&mut self) -> DMATXEN_W {
        DMATXEN_W { w: self }
    }
    #[doc = "Bit 0 - SPI DMA RX enable."]
    #[inline(always)]
    pub fn dmarxen(&mut self) -> DMARXEN_W {
        DMARXEN_W { w: self }
    }
    #[doc = "Writes raw bits to the register."]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u16) -> &mut Self {
        self.0.bits(bits);
        self
    }
}
#[doc = "SPIDMACR is an SPI DMA enable register.\n\nThis register you can [`read`](crate::generic::Reg::read), [`write_with_zero`](crate::generic::Reg::write_with_zero), [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`modify`](crate::generic::Reg::modify). See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [spidmacr](index.html) module"]
pub struct SPIDMACR_SPEC;
impl crate::RegisterSpec for SPIDMACR_SPEC {
    type Ux = u16;
}
#[doc = "`read()` method returns [spidmacr::R](R) reader structure"]
impl crate::Readable for SPIDMACR_SPEC {
    type Reader = R;
}
#[doc = "`write(|w| ..)` method takes [spidmacr::W](W) writer structure"]
impl crate::Writable for SPIDMACR_SPEC {
    type Writer = W;
}
#[doc = "`reset()` method sets SPIDMACR to value 0"]
impl crate::Resettable for SPIDMACR_SPEC {
    #[inline(always)]
    fn reset_value() -> Self::Ux {
        0
    }
}
