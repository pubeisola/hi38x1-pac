#[doc = "Register `PWM_FREQ` reader"]
pub struct R(crate::R<PWM_FREQ_SPEC>);
impl core::ops::Deref for R {
    type Target = crate::R<PWM_FREQ_SPEC>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl From<crate::R<PWM_FREQ_SPEC>> for R {
    #[inline(always)]
    fn from(reader: crate::R<PWM_FREQ_SPEC>) -> Self {
        R(reader)
    }
}
#[doc = "Register `PWM_FREQ` writer"]
pub struct W(crate::W<PWM_FREQ_SPEC>);
impl core::ops::Deref for W {
    type Target = crate::W<PWM_FREQ_SPEC>;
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
impl From<crate::W<PWM_FREQ_SPEC>> for W {
    #[inline(always)]
    fn from(writer: crate::W<PWM_FREQ_SPEC>) -> Self {
        W(writer)
    }
}
#[doc = "Field `pwm_freq` reader - PWM frequency control count value."]
pub struct PWM_FREQ_R(crate::FieldReader<u16, u16>);
impl PWM_FREQ_R {
    pub(crate) fn new(bits: u16) -> Self {
        PWM_FREQ_R(crate::FieldReader::new(bits))
    }
}
impl core::ops::Deref for PWM_FREQ_R {
    type Target = crate::FieldReader<u16, u16>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
#[doc = "Field `pwm_freq` writer - PWM frequency control count value."]
pub struct PWM_FREQ_W<'a> {
    w: &'a mut W,
}
impl<'a> PWM_FREQ_W<'a> {
    #[doc = r"Writes raw bits to the field"]
    #[inline(always)]
    pub unsafe fn bits(self, value: u16) -> &'a mut W {
        self.w.bits = (self.w.bits & !0xffff) | (value as u32 & 0xffff);
        self.w
    }
}
impl R {
    #[doc = "Bits 0:15 - PWM frequency control count value."]
    #[inline(always)]
    pub fn pwm_freq(&self) -> PWM_FREQ_R {
        PWM_FREQ_R::new((self.bits & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15 - PWM frequency control count value."]
    #[inline(always)]
    pub fn pwm_freq(&mut self) -> PWM_FREQ_W {
        PWM_FREQ_W { w: self }
    }
    #[doc = "Writes raw bits to the register."]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.0.bits(bits);
        self
    }
}
#[doc = "PWM_FREQ is the PWM frequency control count value register.\n\nThis register you can [`read`](crate::generic::Reg::read), [`write_with_zero`](crate::generic::Reg::write_with_zero), [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`modify`](crate::generic::Reg::modify). See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [pwm_freq](index.html) module"]
pub struct PWM_FREQ_SPEC;
impl crate::RegisterSpec for PWM_FREQ_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [pwm_freq::R](R) reader structure"]
impl crate::Readable for PWM_FREQ_SPEC {
    type Reader = R;
}
#[doc = "`write(|w| ..)` method takes [pwm_freq::W](W) writer structure"]
impl crate::Writable for PWM_FREQ_SPEC {
    type Writer = W;
}
#[doc = "`reset()` method sets PWM_FREQ to value 0x05dc"]
impl crate::Resettable for PWM_FREQ_SPEC {
    #[inline(always)]
    fn reset_value() -> Self::Ux {
        0x05dc
    }
}
