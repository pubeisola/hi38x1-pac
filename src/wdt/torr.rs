#[doc = "Register `torr` reader"]
pub struct R(crate::R<TORR_SPEC>);
impl core::ops::Deref for R {
    type Target = crate::R<TORR_SPEC>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl From<crate::R<TORR_SPEC>> for R {
    #[inline(always)]
    fn from(reader: crate::R<TORR_SPEC>) -> Self {
        R(reader)
    }
}
#[doc = "Register `torr` writer"]
pub struct W(crate::W<TORR_SPEC>);
impl core::ops::Deref for W {
    type Target = crate::W<TORR_SPEC>;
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
impl From<crate::W<TORR_SPEC>> for W {
    #[inline(always)]
    fn from(writer: crate::W<TORR_SPEC>) -> Self {
        W(writer)
    }
}
#[doc = "Field `top` reader - WDT interval (in clock cycles)"]
pub struct TOP_R(crate::FieldReader<u8, u8>);
impl TOP_R {
    pub(crate) fn new(bits: u8) -> Self {
        TOP_R(crate::FieldReader::new(bits))
    }
}
impl core::ops::Deref for TOP_R {
    type Target = crate::FieldReader<u8, u8>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
#[doc = "Field `top` writer - WDT interval (in clock cycles)"]
pub struct TOP_W<'a> {
    w: &'a mut W,
}
impl<'a> TOP_W<'a> {
    #[doc = r"Writes raw bits to the field"]
    #[inline(always)]
    pub unsafe fn bits(self, value: u8) -> &'a mut W {
        self.w.bits = (self.w.bits & !0x0f) | (value as u32 & 0x0f);
        self.w
    }
}
impl R {
    #[doc = "Bits 0:3 - WDT interval (in clock cycles)"]
    #[inline(always)]
    pub fn top(&self) -> TOP_R {
        TOP_R::new((self.bits & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:3 - WDT interval (in clock cycles)"]
    #[inline(always)]
    pub fn top(&mut self) -> TOP_W {
        TOP_W { w: self }
    }
    #[doc = "Writes raw bits to the register."]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.0.bits(bits);
        self
    }
}
#[doc = "Timerout period register\n\nThis register you can [`read`](crate::generic::Reg::read), [`write_with_zero`](crate::generic::Reg::write_with_zero), [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`modify`](crate::generic::Reg::modify). See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [torr](index.html) module"]
pub struct TORR_SPEC;
impl crate::RegisterSpec for TORR_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [torr::R](R) reader structure"]
impl crate::Readable for TORR_SPEC {
    type Reader = R;
}
#[doc = "`write(|w| ..)` method takes [torr::W](W) writer structure"]
impl crate::Writable for TORR_SPEC {
    type Writer = W;
}
#[doc = "`reset()` method sets torr to value 0"]
impl crate::Resettable for TORR_SPEC {
    #[inline(always)]
    fn reset_value() -> Self::Ux {
        0
    }
}
