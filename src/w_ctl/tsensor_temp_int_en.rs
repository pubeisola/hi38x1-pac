#[doc = "Register `TSENSOR_TEMP_INT_EN` reader"]
pub struct R(crate::R<TSENSOR_TEMP_INT_EN_SPEC>);
impl core::ops::Deref for R {
    type Target = crate::R<TSENSOR_TEMP_INT_EN_SPEC>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl From<crate::R<TSENSOR_TEMP_INT_EN_SPEC>> for R {
    #[inline(always)]
    fn from(reader: crate::R<TSENSOR_TEMP_INT_EN_SPEC>) -> Self {
        R(reader)
    }
}
#[doc = "Register `TSENSOR_TEMP_INT_EN` writer"]
pub struct W(crate::W<TSENSOR_TEMP_INT_EN_SPEC>);
impl core::ops::Deref for W {
    type Target = crate::W<TSENSOR_TEMP_INT_EN_SPEC>;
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
impl From<crate::W<TSENSOR_TEMP_INT_EN_SPEC>> for W {
    #[inline(always)]
    fn from(writer: crate::W<TSENSOR_TEMP_INT_EN_SPEC>) -> Self {
        W(writer)
    }
}
#[doc = "TSensor overtemperature interrupt enable.\n\nValue on reset: 1"]
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TSENSOR_OVERTEMP_INT_EN_A {
    #[doc = "0: disabled."]
    DISABLED = 0,
    #[doc = "1: enabled."]
    ENABLED = 1,
}
impl From<TSENSOR_OVERTEMP_INT_EN_A> for bool {
    #[inline(always)]
    fn from(variant: TSENSOR_OVERTEMP_INT_EN_A) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `tsensor_overtemp_int_en` reader - TSensor overtemperature interrupt enable."]
pub struct TSENSOR_OVERTEMP_INT_EN_R(crate::FieldReader<bool, TSENSOR_OVERTEMP_INT_EN_A>);
impl TSENSOR_OVERTEMP_INT_EN_R {
    pub(crate) fn new(bits: bool) -> Self {
        TSENSOR_OVERTEMP_INT_EN_R(crate::FieldReader::new(bits))
    }
    #[doc = r"Get enumerated values variant"]
    #[inline(always)]
    pub fn variant(&self) -> TSENSOR_OVERTEMP_INT_EN_A {
        match self.bits {
            false => TSENSOR_OVERTEMP_INT_EN_A::DISABLED,
            true => TSENSOR_OVERTEMP_INT_EN_A::ENABLED,
        }
    }
    #[doc = "Checks if the value of the field is `DISABLED`"]
    #[inline(always)]
    pub fn is_disabled(&self) -> bool {
        **self == TSENSOR_OVERTEMP_INT_EN_A::DISABLED
    }
    #[doc = "Checks if the value of the field is `ENABLED`"]
    #[inline(always)]
    pub fn is_enabled(&self) -> bool {
        **self == TSENSOR_OVERTEMP_INT_EN_A::ENABLED
    }
}
impl core::ops::Deref for TSENSOR_OVERTEMP_INT_EN_R {
    type Target = crate::FieldReader<bool, TSENSOR_OVERTEMP_INT_EN_A>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
#[doc = "Field `tsensor_overtemp_int_en` writer - TSensor overtemperature interrupt enable."]
pub struct TSENSOR_OVERTEMP_INT_EN_W<'a> {
    w: &'a mut W,
}
impl<'a> TSENSOR_OVERTEMP_INT_EN_W<'a> {
    #[doc = r"Writes `variant` to the field"]
    #[inline(always)]
    pub fn variant(self, variant: TSENSOR_OVERTEMP_INT_EN_A) -> &'a mut W {
        self.bit(variant.into())
    }
    #[doc = "disabled."]
    #[inline(always)]
    pub fn disabled(self) -> &'a mut W {
        self.variant(TSENSOR_OVERTEMP_INT_EN_A::DISABLED)
    }
    #[doc = "enabled."]
    #[inline(always)]
    pub fn enabled(self) -> &'a mut W {
        self.variant(TSENSOR_OVERTEMP_INT_EN_A::ENABLED)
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
        self.w.bits = (self.w.bits & !(0x01 << 2)) | ((value as u16 & 0x01) << 2);
        self.w
    }
}
#[doc = "TSensor temperature threshold exceeding interrupt enable.\n\nValue on reset: 1"]
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TSENSOR_OUT_THRESH_INT_EN_A {
    #[doc = "0: disabled."]
    DISABLED = 0,
    #[doc = "1: enabled."]
    ENABLED = 1,
}
impl From<TSENSOR_OUT_THRESH_INT_EN_A> for bool {
    #[inline(always)]
    fn from(variant: TSENSOR_OUT_THRESH_INT_EN_A) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `tsensor_out_thresh_int_en` reader - TSensor temperature threshold exceeding interrupt enable."]
pub struct TSENSOR_OUT_THRESH_INT_EN_R(crate::FieldReader<bool, TSENSOR_OUT_THRESH_INT_EN_A>);
impl TSENSOR_OUT_THRESH_INT_EN_R {
    pub(crate) fn new(bits: bool) -> Self {
        TSENSOR_OUT_THRESH_INT_EN_R(crate::FieldReader::new(bits))
    }
    #[doc = r"Get enumerated values variant"]
    #[inline(always)]
    pub fn variant(&self) -> TSENSOR_OUT_THRESH_INT_EN_A {
        match self.bits {
            false => TSENSOR_OUT_THRESH_INT_EN_A::DISABLED,
            true => TSENSOR_OUT_THRESH_INT_EN_A::ENABLED,
        }
    }
    #[doc = "Checks if the value of the field is `DISABLED`"]
    #[inline(always)]
    pub fn is_disabled(&self) -> bool {
        **self == TSENSOR_OUT_THRESH_INT_EN_A::DISABLED
    }
    #[doc = "Checks if the value of the field is `ENABLED`"]
    #[inline(always)]
    pub fn is_enabled(&self) -> bool {
        **self == TSENSOR_OUT_THRESH_INT_EN_A::ENABLED
    }
}
impl core::ops::Deref for TSENSOR_OUT_THRESH_INT_EN_R {
    type Target = crate::FieldReader<bool, TSENSOR_OUT_THRESH_INT_EN_A>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
#[doc = "Field `tsensor_out_thresh_int_en` writer - TSensor temperature threshold exceeding interrupt enable."]
pub struct TSENSOR_OUT_THRESH_INT_EN_W<'a> {
    w: &'a mut W,
}
impl<'a> TSENSOR_OUT_THRESH_INT_EN_W<'a> {
    #[doc = r"Writes `variant` to the field"]
    #[inline(always)]
    pub fn variant(self, variant: TSENSOR_OUT_THRESH_INT_EN_A) -> &'a mut W {
        self.bit(variant.into())
    }
    #[doc = "disabled."]
    #[inline(always)]
    pub fn disabled(self) -> &'a mut W {
        self.variant(TSENSOR_OUT_THRESH_INT_EN_A::DISABLED)
    }
    #[doc = "enabled."]
    #[inline(always)]
    pub fn enabled(self) -> &'a mut W {
        self.variant(TSENSOR_OUT_THRESH_INT_EN_A::ENABLED)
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
#[doc = "TSensor temperature measurement completion interrupt enable.\n\nValue on reset: 1"]
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TSENSOR_DONE_INT_EN_A {
    #[doc = "0: disabled."]
    DISABLED = 0,
    #[doc = "1: enabled."]
    ENABLED = 1,
}
impl From<TSENSOR_DONE_INT_EN_A> for bool {
    #[inline(always)]
    fn from(variant: TSENSOR_DONE_INT_EN_A) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `tsensor_done_int_en` reader - TSensor temperature measurement completion interrupt enable."]
pub struct TSENSOR_DONE_INT_EN_R(crate::FieldReader<bool, TSENSOR_DONE_INT_EN_A>);
impl TSENSOR_DONE_INT_EN_R {
    pub(crate) fn new(bits: bool) -> Self {
        TSENSOR_DONE_INT_EN_R(crate::FieldReader::new(bits))
    }
    #[doc = r"Get enumerated values variant"]
    #[inline(always)]
    pub fn variant(&self) -> TSENSOR_DONE_INT_EN_A {
        match self.bits {
            false => TSENSOR_DONE_INT_EN_A::DISABLED,
            true => TSENSOR_DONE_INT_EN_A::ENABLED,
        }
    }
    #[doc = "Checks if the value of the field is `DISABLED`"]
    #[inline(always)]
    pub fn is_disabled(&self) -> bool {
        **self == TSENSOR_DONE_INT_EN_A::DISABLED
    }
    #[doc = "Checks if the value of the field is `ENABLED`"]
    #[inline(always)]
    pub fn is_enabled(&self) -> bool {
        **self == TSENSOR_DONE_INT_EN_A::ENABLED
    }
}
impl core::ops::Deref for TSENSOR_DONE_INT_EN_R {
    type Target = crate::FieldReader<bool, TSENSOR_DONE_INT_EN_A>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
#[doc = "Field `tsensor_done_int_en` writer - TSensor temperature measurement completion interrupt enable."]
pub struct TSENSOR_DONE_INT_EN_W<'a> {
    w: &'a mut W,
}
impl<'a> TSENSOR_DONE_INT_EN_W<'a> {
    #[doc = r"Writes `variant` to the field"]
    #[inline(always)]
    pub fn variant(self, variant: TSENSOR_DONE_INT_EN_A) -> &'a mut W {
        self.bit(variant.into())
    }
    #[doc = "disabled."]
    #[inline(always)]
    pub fn disabled(self) -> &'a mut W {
        self.variant(TSENSOR_DONE_INT_EN_A::DISABLED)
    }
    #[doc = "enabled."]
    #[inline(always)]
    pub fn enabled(self) -> &'a mut W {
        self.variant(TSENSOR_DONE_INT_EN_A::ENABLED)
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
    #[doc = "Bit 2 - TSensor overtemperature interrupt enable."]
    #[inline(always)]
    pub fn tsensor_overtemp_int_en(&self) -> TSENSOR_OVERTEMP_INT_EN_R {
        TSENSOR_OVERTEMP_INT_EN_R::new(((self.bits >> 2) & 0x01) != 0)
    }
    #[doc = "Bit 1 - TSensor temperature threshold exceeding interrupt enable."]
    #[inline(always)]
    pub fn tsensor_out_thresh_int_en(&self) -> TSENSOR_OUT_THRESH_INT_EN_R {
        TSENSOR_OUT_THRESH_INT_EN_R::new(((self.bits >> 1) & 0x01) != 0)
    }
    #[doc = "Bit 0 - TSensor temperature measurement completion interrupt enable."]
    #[inline(always)]
    pub fn tsensor_done_int_en(&self) -> TSENSOR_DONE_INT_EN_R {
        TSENSOR_DONE_INT_EN_R::new((self.bits & 0x01) != 0)
    }
}
impl W {
    #[doc = "Bit 2 - TSensor overtemperature interrupt enable."]
    #[inline(always)]
    pub fn tsensor_overtemp_int_en(&mut self) -> TSENSOR_OVERTEMP_INT_EN_W {
        TSENSOR_OVERTEMP_INT_EN_W { w: self }
    }
    #[doc = "Bit 1 - TSensor temperature threshold exceeding interrupt enable."]
    #[inline(always)]
    pub fn tsensor_out_thresh_int_en(&mut self) -> TSENSOR_OUT_THRESH_INT_EN_W {
        TSENSOR_OUT_THRESH_INT_EN_W { w: self }
    }
    #[doc = "Bit 0 - TSensor temperature measurement completion interrupt enable."]
    #[inline(always)]
    pub fn tsensor_done_int_en(&mut self) -> TSENSOR_DONE_INT_EN_W {
        TSENSOR_DONE_INT_EN_W { w: self }
    }
    #[doc = "Writes raw bits to the register."]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u16) -> &mut Self {
        self.0.bits(bits);
        self
    }
}
#[doc = "TSENSOR_TEMP_INT_EN is the TSensor interrupt enable register.\n\nThis register you can [`read`](crate::generic::Reg::read), [`write_with_zero`](crate::generic::Reg::write_with_zero), [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`modify`](crate::generic::Reg::modify). See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [tsensor_temp_int_en](index.html) module"]
pub struct TSENSOR_TEMP_INT_EN_SPEC;
impl crate::RegisterSpec for TSENSOR_TEMP_INT_EN_SPEC {
    type Ux = u16;
}
#[doc = "`read()` method returns [tsensor_temp_int_en::R](R) reader structure"]
impl crate::Readable for TSENSOR_TEMP_INT_EN_SPEC {
    type Reader = R;
}
#[doc = "`write(|w| ..)` method takes [tsensor_temp_int_en::W](W) writer structure"]
impl crate::Writable for TSENSOR_TEMP_INT_EN_SPEC {
    type Writer = W;
}
#[doc = "`reset()` method sets TSENSOR_TEMP_INT_EN to value 0xff"]
impl crate::Resettable for TSENSOR_TEMP_INT_EN_SPEC {
    #[inline(always)]
    fn reset_value() -> Self::Ux {
        0xff
    }
}
