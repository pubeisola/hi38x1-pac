#[doc = "Register `TSENSOR_TEMP_LIMIT1` reader"]
pub struct R(crate::R<TSENSOR_TEMP_LIMIT1_SPEC>);
impl core::ops::Deref for R {
    type Target = crate::R<TSENSOR_TEMP_LIMIT1_SPEC>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl From<crate::R<TSENSOR_TEMP_LIMIT1_SPEC>> for R {
    #[inline(always)]
    fn from(reader: crate::R<TSENSOR_TEMP_LIMIT1_SPEC>) -> Self {
        R(reader)
    }
}
#[doc = "Register `TSENSOR_TEMP_LIMIT1` writer"]
pub struct W(crate::W<TSENSOR_TEMP_LIMIT1_SPEC>);
impl core::ops::Deref for W {
    type Target = crate::W<TSENSOR_TEMP_LIMIT1_SPEC>;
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
impl From<crate::W<TSENSOR_TEMP_LIMIT1_SPEC>> for W {
    #[inline(always)]
    fn from(writer: crate::W<TSENSOR_TEMP_LIMIT1_SPEC>) -> Self {
        W(writer)
    }
}
#[doc = "Field `tsensor_temp_high_limit` reader - High temperature threshold in 16-sample averaging single reporting mode or the 16-sample averaging cyclic reporting mode."]
pub struct TSENSOR_TEMP_HIGH_LIMIT_R(crate::FieldReader<u8, u8>);
impl TSENSOR_TEMP_HIGH_LIMIT_R {
    pub(crate) fn new(bits: u8) -> Self {
        TSENSOR_TEMP_HIGH_LIMIT_R(crate::FieldReader::new(bits))
    }
}
impl core::ops::Deref for TSENSOR_TEMP_HIGH_LIMIT_R {
    type Target = crate::FieldReader<u8, u8>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
#[doc = "Field `tsensor_temp_high_limit` writer - High temperature threshold in 16-sample averaging single reporting mode or the 16-sample averaging cyclic reporting mode."]
pub struct TSENSOR_TEMP_HIGH_LIMIT_W<'a> {
    w: &'a mut W,
}
impl<'a> TSENSOR_TEMP_HIGH_LIMIT_W<'a> {
    #[doc = r"Writes raw bits to the field"]
    #[inline(always)]
    pub unsafe fn bits(self, value: u8) -> &'a mut W {
        self.w.bits = (self.w.bits & !0xff) | (value as u16 & 0xff);
        self.w
    }
}
impl R {
    #[doc = "Bits 0:7 - High temperature threshold in 16-sample averaging single reporting mode or the 16-sample averaging cyclic reporting mode."]
    #[inline(always)]
    pub fn tsensor_temp_high_limit(&self) -> TSENSOR_TEMP_HIGH_LIMIT_R {
        TSENSOR_TEMP_HIGH_LIMIT_R::new((self.bits & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 0:7 - High temperature threshold in 16-sample averaging single reporting mode or the 16-sample averaging cyclic reporting mode."]
    #[inline(always)]
    pub fn tsensor_temp_high_limit(&mut self) -> TSENSOR_TEMP_HIGH_LIMIT_W {
        TSENSOR_TEMP_HIGH_LIMIT_W { w: self }
    }
    #[doc = "Writes raw bits to the register."]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u16) -> &mut Self {
        self.0.bits(bits);
        self
    }
}
#[doc = "TSENSOR_TEMP_LIMIT1 is the TSensor temperature upper threshold register.\n\nThis register you can [`read`](crate::generic::Reg::read), [`write_with_zero`](crate::generic::Reg::write_with_zero), [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`modify`](crate::generic::Reg::modify). See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [tsensor_temp_limit1](index.html) module"]
pub struct TSENSOR_TEMP_LIMIT1_SPEC;
impl crate::RegisterSpec for TSENSOR_TEMP_LIMIT1_SPEC {
    type Ux = u16;
}
#[doc = "`read()` method returns [tsensor_temp_limit1::R](R) reader structure"]
impl crate::Readable for TSENSOR_TEMP_LIMIT1_SPEC {
    type Reader = R;
}
#[doc = "`write(|w| ..)` method takes [tsensor_temp_limit1::W](W) writer structure"]
impl crate::Writable for TSENSOR_TEMP_LIMIT1_SPEC {
    type Writer = W;
}
#[doc = "`reset()` method sets TSENSOR_TEMP_LIMIT1 to value 0"]
impl crate::Resettable for TSENSOR_TEMP_LIMIT1_SPEC {
    #[inline(always)]
    fn reset_value() -> Self::Ux {
        0
    }
}
