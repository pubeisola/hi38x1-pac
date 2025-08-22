#[doc = "Register `TSENSOR_AUTO_REFRESH_PERIOD` reader"]
pub struct R(crate::R<TSENSOR_AUTO_REFRESH_PERIOD_SPEC>);
impl core::ops::Deref for R {
    type Target = crate::R<TSENSOR_AUTO_REFRESH_PERIOD_SPEC>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl From<crate::R<TSENSOR_AUTO_REFRESH_PERIOD_SPEC>> for R {
    #[inline(always)]
    fn from(reader: crate::R<TSENSOR_AUTO_REFRESH_PERIOD_SPEC>) -> Self {
        R(reader)
    }
}
#[doc = "Register `TSENSOR_AUTO_REFRESH_PERIOD` writer"]
pub struct W(crate::W<TSENSOR_AUTO_REFRESH_PERIOD_SPEC>);
impl core::ops::Deref for W {
    type Target = crate::W<TSENSOR_AUTO_REFRESH_PERIOD_SPEC>;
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
impl From<crate::W<TSENSOR_AUTO_REFRESH_PERIOD_SPEC>> for W {
    #[inline(always)]
    fn from(writer: crate::W<TSENSOR_AUTO_REFRESH_PERIOD_SPEC>) -> Self {
        W(writer)
    }
}
#[doc = "Field `tsensor_auto_refresh_period` reader - TSensor automatic detection period (number of 32 kHz clock cycles)."]
pub struct TSENSOR_AUTO_REFRESH_PERIOD_R(crate::FieldReader<u16, u16>);
impl TSENSOR_AUTO_REFRESH_PERIOD_R {
    pub(crate) fn new(bits: u16) -> Self {
        TSENSOR_AUTO_REFRESH_PERIOD_R(crate::FieldReader::new(bits))
    }
}
impl core::ops::Deref for TSENSOR_AUTO_REFRESH_PERIOD_R {
    type Target = crate::FieldReader<u16, u16>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
#[doc = "Field `tsensor_auto_refresh_period` writer - TSensor automatic detection period (number of 32 kHz clock cycles)."]
pub struct TSENSOR_AUTO_REFRESH_PERIOD_W<'a> {
    w: &'a mut W,
}
impl<'a> TSENSOR_AUTO_REFRESH_PERIOD_W<'a> {
    #[doc = r"Writes raw bits to the field"]
    #[inline(always)]
    pub unsafe fn bits(self, value: u16) -> &'a mut W {
        self.w.bits = (self.w.bits & !0xffff) | (value as u16 & 0xffff);
        self.w
    }
}
impl R {
    #[doc = "Bits 0:15 - TSensor automatic detection period (number of 32 kHz clock cycles)."]
    #[inline(always)]
    pub fn tsensor_auto_refresh_period(&self) -> TSENSOR_AUTO_REFRESH_PERIOD_R {
        TSENSOR_AUTO_REFRESH_PERIOD_R::new((self.bits & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15 - TSensor automatic detection period (number of 32 kHz clock cycles)."]
    #[inline(always)]
    pub fn tsensor_auto_refresh_period(&mut self) -> TSENSOR_AUTO_REFRESH_PERIOD_W {
        TSENSOR_AUTO_REFRESH_PERIOD_W { w: self }
    }
    #[doc = "Writes raw bits to the register."]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u16) -> &mut Self {
        self.0.bits(bits);
        self
    }
}
#[doc = "TSENSOR_AUTO_REFRESH_PERIOD is the TSensor automatic detection period configuration register.\n\nThis register you can [`read`](crate::generic::Reg::read), [`write_with_zero`](crate::generic::Reg::write_with_zero), [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`modify`](crate::generic::Reg::modify). See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [tsensor_auto_refresh_period](index.html) module"]
pub struct TSENSOR_AUTO_REFRESH_PERIOD_SPEC;
impl crate::RegisterSpec for TSENSOR_AUTO_REFRESH_PERIOD_SPEC {
    type Ux = u16;
}
#[doc = "`read()` method returns [tsensor_auto_refresh_period::R](R) reader structure"]
impl crate::Readable for TSENSOR_AUTO_REFRESH_PERIOD_SPEC {
    type Reader = R;
}
#[doc = "`write(|w| ..)` method takes [tsensor_auto_refresh_period::W](W) writer structure"]
impl crate::Writable for TSENSOR_AUTO_REFRESH_PERIOD_SPEC {
    type Writer = W;
}
#[doc = "`reset()` method sets TSENSOR_AUTO_REFRESH_PERIOD to value 0xffff"]
impl crate::Resettable for TSENSOR_AUTO_REFRESH_PERIOD_SPEC {
    #[inline(always)]
    fn reset_value() -> Self::Ux {
        0xffff
    }
}
