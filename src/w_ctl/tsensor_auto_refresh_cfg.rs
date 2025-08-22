#[doc = "Register `TSENSOR_AUTO_REFRESH_CFG` reader"]
pub struct R(crate::R<TSENSOR_AUTO_REFRESH_CFG_SPEC>);
impl core::ops::Deref for R {
    type Target = crate::R<TSENSOR_AUTO_REFRESH_CFG_SPEC>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl From<crate::R<TSENSOR_AUTO_REFRESH_CFG_SPEC>> for R {
    #[inline(always)]
    fn from(reader: crate::R<TSENSOR_AUTO_REFRESH_CFG_SPEC>) -> Self {
        R(reader)
    }
}
#[doc = "Register `TSENSOR_AUTO_REFRESH_CFG` writer"]
pub struct W(crate::W<TSENSOR_AUTO_REFRESH_CFG_SPEC>);
impl core::ops::Deref for W {
    type Target = crate::W<TSENSOR_AUTO_REFRESH_CFG_SPEC>;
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
impl From<crate::W<TSENSOR_AUTO_REFRESH_CFG_SPEC>> for W {
    #[inline(always)]
    fn from(writer: crate::W<TSENSOR_AUTO_REFRESH_CFG_SPEC>) -> Self {
        W(writer)
    }
}
#[doc = "Periodic detection enable in 16-sample averaging cyclic reporting mode.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TSENSOR_AUTO_REFRESH_ENABLE_A {
    #[doc = "0: disabled."]
    DISABLED = 0,
    #[doc = "1: enabled."]
    ENABLED = 1,
}
impl From<TSENSOR_AUTO_REFRESH_ENABLE_A> for bool {
    #[inline(always)]
    fn from(variant: TSENSOR_AUTO_REFRESH_ENABLE_A) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `tsensor_auto_refresh_enable` reader - Periodic detection enable in 16-sample averaging cyclic reporting mode."]
pub struct TSENSOR_AUTO_REFRESH_ENABLE_R(crate::FieldReader<bool, TSENSOR_AUTO_REFRESH_ENABLE_A>);
impl TSENSOR_AUTO_REFRESH_ENABLE_R {
    pub(crate) fn new(bits: bool) -> Self {
        TSENSOR_AUTO_REFRESH_ENABLE_R(crate::FieldReader::new(bits))
    }
    #[doc = r"Get enumerated values variant"]
    #[inline(always)]
    pub fn variant(&self) -> TSENSOR_AUTO_REFRESH_ENABLE_A {
        match self.bits {
            false => TSENSOR_AUTO_REFRESH_ENABLE_A::DISABLED,
            true => TSENSOR_AUTO_REFRESH_ENABLE_A::ENABLED,
        }
    }
    #[doc = "Checks if the value of the field is `DISABLED`"]
    #[inline(always)]
    pub fn is_disabled(&self) -> bool {
        **self == TSENSOR_AUTO_REFRESH_ENABLE_A::DISABLED
    }
    #[doc = "Checks if the value of the field is `ENABLED`"]
    #[inline(always)]
    pub fn is_enabled(&self) -> bool {
        **self == TSENSOR_AUTO_REFRESH_ENABLE_A::ENABLED
    }
}
impl core::ops::Deref for TSENSOR_AUTO_REFRESH_ENABLE_R {
    type Target = crate::FieldReader<bool, TSENSOR_AUTO_REFRESH_ENABLE_A>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
#[doc = "Field `tsensor_auto_refresh_enable` writer - Periodic detection enable in 16-sample averaging cyclic reporting mode."]
pub struct TSENSOR_AUTO_REFRESH_ENABLE_W<'a> {
    w: &'a mut W,
}
impl<'a> TSENSOR_AUTO_REFRESH_ENABLE_W<'a> {
    #[doc = r"Writes `variant` to the field"]
    #[inline(always)]
    pub fn variant(self, variant: TSENSOR_AUTO_REFRESH_ENABLE_A) -> &'a mut W {
        self.bit(variant.into())
    }
    #[doc = "disabled."]
    #[inline(always)]
    pub fn disabled(self) -> &'a mut W {
        self.variant(TSENSOR_AUTO_REFRESH_ENABLE_A::DISABLED)
    }
    #[doc = "enabled."]
    #[inline(always)]
    pub fn enabled(self) -> &'a mut W {
        self.variant(TSENSOR_AUTO_REFRESH_ENABLE_A::ENABLED)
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
    #[doc = "Bit 0 - Periodic detection enable in 16-sample averaging cyclic reporting mode."]
    #[inline(always)]
    pub fn tsensor_auto_refresh_enable(&self) -> TSENSOR_AUTO_REFRESH_ENABLE_R {
        TSENSOR_AUTO_REFRESH_ENABLE_R::new((self.bits & 0x01) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Periodic detection enable in 16-sample averaging cyclic reporting mode."]
    #[inline(always)]
    pub fn tsensor_auto_refresh_enable(&mut self) -> TSENSOR_AUTO_REFRESH_ENABLE_W {
        TSENSOR_AUTO_REFRESH_ENABLE_W { w: self }
    }
    #[doc = "Writes raw bits to the register."]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u16) -> &mut Self {
        self.0.bits(bits);
        self
    }
}
#[doc = "TSENSOR_AUTO_REFRESH_CFG is the TSensor automatic detection enable control register.\n\nThis register you can [`read`](crate::generic::Reg::read), [`write_with_zero`](crate::generic::Reg::write_with_zero), [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`modify`](crate::generic::Reg::modify). See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [tsensor_auto_refresh_cfg](index.html) module"]
pub struct TSENSOR_AUTO_REFRESH_CFG_SPEC;
impl crate::RegisterSpec for TSENSOR_AUTO_REFRESH_CFG_SPEC {
    type Ux = u16;
}
#[doc = "`read()` method returns [tsensor_auto_refresh_cfg::R](R) reader structure"]
impl crate::Readable for TSENSOR_AUTO_REFRESH_CFG_SPEC {
    type Reader = R;
}
#[doc = "`write(|w| ..)` method takes [tsensor_auto_refresh_cfg::W](W) writer structure"]
impl crate::Writable for TSENSOR_AUTO_REFRESH_CFG_SPEC {
    type Writer = W;
}
#[doc = "`reset()` method sets TSENSOR_AUTO_REFRESH_CFG to value 0"]
impl crate::Resettable for TSENSOR_AUTO_REFRESH_CFG_SPEC {
    #[inline(always)]
    fn reset_value() -> Self::Ux {
        0
    }
}
