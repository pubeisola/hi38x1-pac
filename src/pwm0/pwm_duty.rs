#[doc = "Register `PWM_DUTY` reader"]
pub struct R(crate::R<PWM_DUTY_SPEC>);
impl core::ops::Deref for R {
    type Target = crate::R<PWM_DUTY_SPEC>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl From<crate::R<PWM_DUTY_SPEC>> for R {
    #[inline(always)]
    fn from(reader: crate::R<PWM_DUTY_SPEC>) -> Self {
        R(reader)
    }
}
#[doc = "Register `PWM_DUTY` writer"]
pub struct W(crate::W<PWM_DUTY_SPEC>);
impl core::ops::Deref for W {
    type Target = crate::W<PWM_DUTY_SPEC>;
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
impl From<crate::W<PWM_DUTY_SPEC>> for W {
    #[inline(always)]
    fn from(writer: crate::W<PWM_DUTY_SPEC>) -> Self {
        W(writer)
    }
}
#[doc = "Field `pwm_duty` reader - PWM duty cycle control count value."]
pub struct PWM_DUTY_R(crate::FieldReader<u16, u16>);
impl PWM_DUTY_R {
    pub(crate) fn new(bits: u16) -> Self {
        PWM_DUTY_R(crate::FieldReader::new(bits))
    }
}
impl core::ops::Deref for PWM_DUTY_R {
    type Target = crate::FieldReader<u16, u16>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
#[doc = "Field `pwm_duty` writer - PWM duty cycle control count value."]
pub struct PWM_DUTY_W<'a> {
    w: &'a mut W,
}
impl<'a> PWM_DUTY_W<'a> {
    #[doc = r"Writes raw bits to the field"]
    #[inline(always)]
    pub unsafe fn bits(self, value: u16) -> &'a mut W {
        self.w.bits = (self.w.bits & !0xffff) | (value as u32 & 0xffff);
        self.w
    }
}
impl R {
    #[doc = "Bits 0:15 - PWM duty cycle control count value."]
    #[inline(always)]
    pub fn pwm_duty(&self) -> PWM_DUTY_R {
        PWM_DUTY_R::new((self.bits & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15 - PWM duty cycle control count value."]
    #[inline(always)]
    pub fn pwm_duty(&mut self) -> PWM_DUTY_W {
        PWM_DUTY_W { w: self }
    }
    #[doc = "Writes raw bits to the register."]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.0.bits(bits);
        self
    }
}
#[doc = "PWM_DUTY is the PWM duty cycle count value register.\n\nThis register you can [`read`](crate::generic::Reg::read), [`write_with_zero`](crate::generic::Reg::write_with_zero), [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`modify`](crate::generic::Reg::modify). See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [pwm_duty](index.html) module"]
pub struct PWM_DUTY_SPEC;
impl crate::RegisterSpec for PWM_DUTY_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [pwm_duty::R](R) reader structure"]
impl crate::Readable for PWM_DUTY_SPEC {
    type Reader = R;
}
#[doc = "`write(|w| ..)` method takes [pwm_duty::W](W) writer structure"]
impl crate::Writable for PWM_DUTY_SPEC {
    type Writer = W;
}
#[doc = "`reset()` method sets PWM_DUTY to value 0x02ee"]
impl crate::Resettable for PWM_DUTY_SPEC {
    #[inline(always)]
    fn reset_value() -> Self::Ux {
        0x02ee
    }
}
