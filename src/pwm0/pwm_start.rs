#[doc = "Register `PWM_START` reader"]
pub struct R(crate::R<PWM_START_SPEC>);
impl core::ops::Deref for R {
    type Target = crate::R<PWM_START_SPEC>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl From<crate::R<PWM_START_SPEC>> for R {
    #[inline(always)]
    fn from(reader: crate::R<PWM_START_SPEC>) -> Self {
        R(reader)
    }
}
#[doc = "Register `PWM_START` writer"]
pub struct W(crate::W<PWM_START_SPEC>);
impl core::ops::Deref for W {
    type Target = crate::W<PWM_START_SPEC>;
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
impl From<crate::W<PWM_START_SPEC>> for W {
    #[inline(always)]
    fn from(writer: crate::W<PWM_START_SPEC>) -> Self {
        W(writer)
    }
}
#[doc = "PWM configuration enforce register.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PWM_START_A {
    #[doc = "0: disabled."]
    DISABLED = 0,
    #[doc = "1: enabled."]
    ENABLED = 1,
}
impl From<PWM_START_A> for bool {
    #[inline(always)]
    fn from(variant: PWM_START_A) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `pwm_start` reader - PWM configuration enforce register."]
pub struct PWM_START_R(crate::FieldReader<bool, PWM_START_A>);
impl PWM_START_R {
    pub(crate) fn new(bits: bool) -> Self {
        PWM_START_R(crate::FieldReader::new(bits))
    }
    #[doc = r"Get enumerated values variant"]
    #[inline(always)]
    pub fn variant(&self) -> PWM_START_A {
        match self.bits {
            false => PWM_START_A::DISABLED,
            true => PWM_START_A::ENABLED,
        }
    }
    #[doc = "Checks if the value of the field is `DISABLED`"]
    #[inline(always)]
    pub fn is_disabled(&self) -> bool {
        **self == PWM_START_A::DISABLED
    }
    #[doc = "Checks if the value of the field is `ENABLED`"]
    #[inline(always)]
    pub fn is_enabled(&self) -> bool {
        **self == PWM_START_A::ENABLED
    }
}
impl core::ops::Deref for PWM_START_R {
    type Target = crate::FieldReader<bool, PWM_START_A>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
#[doc = "Field `pwm_start` writer - PWM configuration enforce register."]
pub struct PWM_START_W<'a> {
    w: &'a mut W,
}
impl<'a> PWM_START_W<'a> {
    #[doc = r"Writes `variant` to the field"]
    #[inline(always)]
    pub fn variant(self, variant: PWM_START_A) -> &'a mut W {
        self.bit(variant.into())
    }
    #[doc = "disabled."]
    #[inline(always)]
    pub fn disabled(self) -> &'a mut W {
        self.variant(PWM_START_A::DISABLED)
    }
    #[doc = "enabled."]
    #[inline(always)]
    pub fn enabled(self) -> &'a mut W {
        self.variant(PWM_START_A::ENABLED)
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
        self.w.bits = (self.w.bits & !0x01) | (value as u32 & 0x01);
        self.w
    }
}
impl R {
    #[doc = "Bit 0 - PWM configuration enforce register."]
    #[inline(always)]
    pub fn pwm_start(&self) -> PWM_START_R {
        PWM_START_R::new((self.bits & 0x01) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - PWM configuration enforce register."]
    #[inline(always)]
    pub fn pwm_start(&mut self) -> PWM_START_W {
        PWM_START_W { w: self }
    }
    #[doc = "Writes raw bits to the register."]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.0.bits(bits);
        self
    }
}
#[doc = "PWM_START is the PWM configuration enforce register.\n\nThis register you can [`read`](crate::generic::Reg::read), [`write_with_zero`](crate::generic::Reg::write_with_zero), [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`modify`](crate::generic::Reg::modify). See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [pwm_start](index.html) module"]
pub struct PWM_START_SPEC;
impl crate::RegisterSpec for PWM_START_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [pwm_start::R](R) reader structure"]
impl crate::Readable for PWM_START_SPEC {
    type Reader = R;
}
#[doc = "`write(|w| ..)` method takes [pwm_start::W](W) writer structure"]
impl crate::Writable for PWM_START_SPEC {
    type Writer = W;
}
#[doc = "`reset()` method sets PWM_START to value 0"]
impl crate::Resettable for PWM_START_SPEC {
    #[inline(always)]
    fn reset_value() -> Self::Ux {
        0
    }
}
