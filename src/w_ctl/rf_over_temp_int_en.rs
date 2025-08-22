#[doc = "Register `RF_OVER_TEMP_INT_EN` reader"]
pub struct R(crate::R<RF_OVER_TEMP_INT_EN_SPEC>);
impl core::ops::Deref for R {
    type Target = crate::R<RF_OVER_TEMP_INT_EN_SPEC>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl From<crate::R<RF_OVER_TEMP_INT_EN_SPEC>> for R {
    #[inline(always)]
    fn from(reader: crate::R<RF_OVER_TEMP_INT_EN_SPEC>) -> Self {
        R(reader)
    }
}
#[doc = "Register `RF_OVER_TEMP_INT_EN` writer"]
pub struct W(crate::W<RF_OVER_TEMP_INT_EN_SPEC>);
impl core::ops::Deref for W {
    type Target = crate::W<RF_OVER_TEMP_INT_EN_SPEC>;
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
impl From<crate::W<RF_OVER_TEMP_INT_EN_SPEC>> for W {
    #[inline(always)]
    fn from(writer: crate::W<RF_OVER_TEMP_INT_EN_SPEC>) -> Self {
        W(writer)
    }
}
#[doc = "Overtemperature interrupt enable.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RF_OVER_TEMP_INT_EN_A {
    #[doc = "0: disabled."]
    DISABLED = 0,
    #[doc = "1: enabled."]
    ENABLED = 1,
}
impl From<RF_OVER_TEMP_INT_EN_A> for bool {
    #[inline(always)]
    fn from(variant: RF_OVER_TEMP_INT_EN_A) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `rf_over_temp_int_en` reader - Overtemperature interrupt enable."]
pub struct RF_OVER_TEMP_INT_EN_R(crate::FieldReader<bool, RF_OVER_TEMP_INT_EN_A>);
impl RF_OVER_TEMP_INT_EN_R {
    pub(crate) fn new(bits: bool) -> Self {
        RF_OVER_TEMP_INT_EN_R(crate::FieldReader::new(bits))
    }
    #[doc = r"Get enumerated values variant"]
    #[inline(always)]
    pub fn variant(&self) -> RF_OVER_TEMP_INT_EN_A {
        match self.bits {
            false => RF_OVER_TEMP_INT_EN_A::DISABLED,
            true => RF_OVER_TEMP_INT_EN_A::ENABLED,
        }
    }
    #[doc = "Checks if the value of the field is `DISABLED`"]
    #[inline(always)]
    pub fn is_disabled(&self) -> bool {
        **self == RF_OVER_TEMP_INT_EN_A::DISABLED
    }
    #[doc = "Checks if the value of the field is `ENABLED`"]
    #[inline(always)]
    pub fn is_enabled(&self) -> bool {
        **self == RF_OVER_TEMP_INT_EN_A::ENABLED
    }
}
impl core::ops::Deref for RF_OVER_TEMP_INT_EN_R {
    type Target = crate::FieldReader<bool, RF_OVER_TEMP_INT_EN_A>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
#[doc = "Field `rf_over_temp_int_en` writer - Overtemperature interrupt enable."]
pub struct RF_OVER_TEMP_INT_EN_W<'a> {
    w: &'a mut W,
}
impl<'a> RF_OVER_TEMP_INT_EN_W<'a> {
    #[doc = r"Writes `variant` to the field"]
    #[inline(always)]
    pub fn variant(self, variant: RF_OVER_TEMP_INT_EN_A) -> &'a mut W {
        self.bit(variant.into())
    }
    #[doc = "disabled."]
    #[inline(always)]
    pub fn disabled(self) -> &'a mut W {
        self.variant(RF_OVER_TEMP_INT_EN_A::DISABLED)
    }
    #[doc = "enabled."]
    #[inline(always)]
    pub fn enabled(self) -> &'a mut W {
        self.variant(RF_OVER_TEMP_INT_EN_A::ENABLED)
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
    #[doc = "Bit 0 - Overtemperature interrupt enable."]
    #[inline(always)]
    pub fn rf_over_temp_int_en(&self) -> RF_OVER_TEMP_INT_EN_R {
        RF_OVER_TEMP_INT_EN_R::new((self.bits & 0x01) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Overtemperature interrupt enable."]
    #[inline(always)]
    pub fn rf_over_temp_int_en(&mut self) -> RF_OVER_TEMP_INT_EN_W {
        RF_OVER_TEMP_INT_EN_W { w: self }
    }
    #[doc = "Writes raw bits to the register."]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u16) -> &mut Self {
        self.0.bits(bits);
        self
    }
}
#[doc = "RF_OVER_TEMP_INT_EN is the RF TEMP overtemperature interrupt enable register.\n\nThis register you can [`read`](crate::generic::Reg::read), [`write_with_zero`](crate::generic::Reg::write_with_zero), [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`modify`](crate::generic::Reg::modify). See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [rf_over_temp_int_en](index.html) module"]
pub struct RF_OVER_TEMP_INT_EN_SPEC;
impl crate::RegisterSpec for RF_OVER_TEMP_INT_EN_SPEC {
    type Ux = u16;
}
#[doc = "`read()` method returns [rf_over_temp_int_en::R](R) reader structure"]
impl crate::Readable for RF_OVER_TEMP_INT_EN_SPEC {
    type Reader = R;
}
#[doc = "`write(|w| ..)` method takes [rf_over_temp_int_en::W](W) writer structure"]
impl crate::Writable for RF_OVER_TEMP_INT_EN_SPEC {
    type Writer = W;
}
#[doc = "`reset()` method sets RF_OVER_TEMP_INT_EN to value 0"]
impl crate::Resettable for RF_OVER_TEMP_INT_EN_SPEC {
    #[inline(always)]
    fn reset_value() -> Self::Ux {
        0
    }
}
