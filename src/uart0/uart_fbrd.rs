#[doc = "Register `UART_FBRD` reader"]
pub struct R(crate::R<UART_FBRD_SPEC>);
impl core::ops::Deref for R {
    type Target = crate::R<UART_FBRD_SPEC>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl From<crate::R<UART_FBRD_SPEC>> for R {
    #[inline(always)]
    fn from(reader: crate::R<UART_FBRD_SPEC>) -> Self {
        R(reader)
    }
}
#[doc = "Register `UART_FBRD` writer"]
pub struct W(crate::W<UART_FBRD_SPEC>);
impl core::ops::Deref for W {
    type Target = crate::W<UART_FBRD_SPEC>;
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
impl From<crate::W<UART_FBRD_SPEC>> for W {
    #[inline(always)]
    fn from(writer: crate::W<UART_FBRD_SPEC>) -> Self {
        W(writer)
    }
}
#[doc = "Field `banddivfrac` reader - Frequency divider value for the fractional part of the baud rate."]
pub struct BANDDIVFRAC_R(crate::FieldReader<u8, u8>);
impl BANDDIVFRAC_R {
    pub(crate) fn new(bits: u8) -> Self {
        BANDDIVFRAC_R(crate::FieldReader::new(bits))
    }
}
impl core::ops::Deref for BANDDIVFRAC_R {
    type Target = crate::FieldReader<u8, u8>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
#[doc = "Field `banddivfrac` writer - Frequency divider value for the fractional part of the baud rate."]
pub struct BANDDIVFRAC_W<'a> {
    w: &'a mut W,
}
impl<'a> BANDDIVFRAC_W<'a> {
    #[doc = r"Writes raw bits to the field"]
    #[inline(always)]
    pub unsafe fn bits(self, value: u8) -> &'a mut W {
        self.w.bits = (self.w.bits & !0x3f) | (value as u8 & 0x3f);
        self.w
    }
}
impl R {
    #[doc = "Bits 0:5 - Frequency divider value for the fractional part of the baud rate."]
    #[inline(always)]
    pub fn banddivfrac(&self) -> BANDDIVFRAC_R {
        BANDDIVFRAC_R::new((self.bits & 0x3f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:5 - Frequency divider value for the fractional part of the baud rate."]
    #[inline(always)]
    pub fn banddivfrac(&mut self) -> BANDDIVFRAC_W {
        BANDDIVFRAC_W { w: self }
    }
    #[doc = "Writes raw bits to the register."]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u8) -> &mut Self {
        self.0.bits(bits);
        self
    }
}
#[doc = "UART_FBRD is the fractional baud rate register.\n\nThis register you can [`read`](crate::generic::Reg::read), [`write_with_zero`](crate::generic::Reg::write_with_zero), [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`modify`](crate::generic::Reg::modify). See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [uart_fbrd](index.html) module"]
pub struct UART_FBRD_SPEC;
impl crate::RegisterSpec for UART_FBRD_SPEC {
    type Ux = u8;
}
#[doc = "`read()` method returns [uart_fbrd::R](R) reader structure"]
impl crate::Readable for UART_FBRD_SPEC {
    type Reader = R;
}
#[doc = "`write(|w| ..)` method takes [uart_fbrd::W](W) writer structure"]
impl crate::Writable for UART_FBRD_SPEC {
    type Writer = W;
}
#[doc = "`reset()` method sets UART_FBRD to value 0"]
impl crate::Resettable for UART_FBRD_SPEC {
    #[inline(always)]
    fn reset_value() -> Self::Ux {
        0
    }
}
