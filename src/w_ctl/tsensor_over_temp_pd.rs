#[doc = "Register `TSENSOR_OVER_TEMP_PD` reader"]
pub struct R(crate::R<TSENSOR_OVER_TEMP_PD_SPEC>);
impl core::ops::Deref for R {
    type Target = crate::R<TSENSOR_OVER_TEMP_PD_SPEC>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl From<crate::R<TSENSOR_OVER_TEMP_PD_SPEC>> for R {
    #[inline(always)]
    fn from(reader: crate::R<TSENSOR_OVER_TEMP_PD_SPEC>) -> Self {
        R(reader)
    }
}
#[doc = "Register `TSENSOR_OVER_TEMP_PD` writer"]
pub struct W(crate::W<TSENSOR_OVER_TEMP_PD_SPEC>);
impl core::ops::Deref for W {
    type Target = crate::W<TSENSOR_OVER_TEMP_PD_SPEC>;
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
impl From<crate::W<TSENSOR_OVER_TEMP_PD_SPEC>> for W {
    #[inline(always)]
    fn from(writer: crate::W<TSENSOR_OVER_TEMP_PD_SPEC>) -> Self {
        W(writer)
    }
}
#[doc = "Overtemperature power-off protection enable in 16-sample averaging single reporting mode or 16-sample averaging cyclic reporting mode.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TSENSOR_OVERTEMP_PD_EN_A {
    #[doc = "0: disabled."]
    DISABLED = 0,
    #[doc = "1: enabled."]
    ENABLED = 1,
}
impl From<TSENSOR_OVERTEMP_PD_EN_A> for bool {
    #[inline(always)]
    fn from(variant: TSENSOR_OVERTEMP_PD_EN_A) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `tsensor_overtemp_pd_en` reader - Overtemperature power-off protection enable in 16-sample averaging single reporting mode or 16-sample averaging cyclic reporting mode."]
pub struct TSENSOR_OVERTEMP_PD_EN_R(crate::FieldReader<bool, TSENSOR_OVERTEMP_PD_EN_A>);
impl TSENSOR_OVERTEMP_PD_EN_R {
    pub(crate) fn new(bits: bool) -> Self {
        TSENSOR_OVERTEMP_PD_EN_R(crate::FieldReader::new(bits))
    }
    #[doc = r"Get enumerated values variant"]
    #[inline(always)]
    pub fn variant(&self) -> TSENSOR_OVERTEMP_PD_EN_A {
        match self.bits {
            false => TSENSOR_OVERTEMP_PD_EN_A::DISABLED,
            true => TSENSOR_OVERTEMP_PD_EN_A::ENABLED,
        }
    }
    #[doc = "Checks if the value of the field is `DISABLED`"]
    #[inline(always)]
    pub fn is_disabled(&self) -> bool {
        **self == TSENSOR_OVERTEMP_PD_EN_A::DISABLED
    }
    #[doc = "Checks if the value of the field is `ENABLED`"]
    #[inline(always)]
    pub fn is_enabled(&self) -> bool {
        **self == TSENSOR_OVERTEMP_PD_EN_A::ENABLED
    }
}
impl core::ops::Deref for TSENSOR_OVERTEMP_PD_EN_R {
    type Target = crate::FieldReader<bool, TSENSOR_OVERTEMP_PD_EN_A>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
#[doc = "Field `tsensor_overtemp_pd_en` writer - Overtemperature power-off protection enable in 16-sample averaging single reporting mode or 16-sample averaging cyclic reporting mode."]
pub struct TSENSOR_OVERTEMP_PD_EN_W<'a> {
    w: &'a mut W,
}
impl<'a> TSENSOR_OVERTEMP_PD_EN_W<'a> {
    #[doc = r"Writes `variant` to the field"]
    #[inline(always)]
    pub fn variant(self, variant: TSENSOR_OVERTEMP_PD_EN_A) -> &'a mut W {
        self.bit(variant.into())
    }
    #[doc = "disabled."]
    #[inline(always)]
    pub fn disabled(self) -> &'a mut W {
        self.variant(TSENSOR_OVERTEMP_PD_EN_A::DISABLED)
    }
    #[doc = "enabled."]
    #[inline(always)]
    pub fn enabled(self) -> &'a mut W {
        self.variant(TSENSOR_OVERTEMP_PD_EN_A::ENABLED)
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
        self.w.bits = (self.w.bits & !(0x01 << 10)) | ((value as u16 & 0x01) << 10);
        self.w
    }
}
#[doc = "Field `tsensor_overtemp_pd_thresh` reader - Overtemperature power-off protection threshold in 16-sample averaging single reporting mode or 16-sample averaging cyclic reporting mode."]
pub struct TSENSOR_OVERTEMP_PD_THRESH_R(crate::FieldReader<u8, u8>);
impl TSENSOR_OVERTEMP_PD_THRESH_R {
    pub(crate) fn new(bits: u8) -> Self {
        TSENSOR_OVERTEMP_PD_THRESH_R(crate::FieldReader::new(bits))
    }
}
impl core::ops::Deref for TSENSOR_OVERTEMP_PD_THRESH_R {
    type Target = crate::FieldReader<u8, u8>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
#[doc = "Field `tsensor_overtemp_pd_thresh` writer - Overtemperature power-off protection threshold in 16-sample averaging single reporting mode or 16-sample averaging cyclic reporting mode."]
pub struct TSENSOR_OVERTEMP_PD_THRESH_W<'a> {
    w: &'a mut W,
}
impl<'a> TSENSOR_OVERTEMP_PD_THRESH_W<'a> {
    #[doc = r"Writes raw bits to the field"]
    #[inline(always)]
    pub unsafe fn bits(self, value: u8) -> &'a mut W {
        self.w.bits = (self.w.bits & !0xff) | (value as u16 & 0xff);
        self.w
    }
}
impl R {
    #[doc = "Bit 10 - Overtemperature power-off protection enable in 16-sample averaging single reporting mode or 16-sample averaging cyclic reporting mode."]
    #[inline(always)]
    pub fn tsensor_overtemp_pd_en(&self) -> TSENSOR_OVERTEMP_PD_EN_R {
        TSENSOR_OVERTEMP_PD_EN_R::new(((self.bits >> 10) & 0x01) != 0)
    }
    #[doc = "Bits 0:7 - Overtemperature power-off protection threshold in 16-sample averaging single reporting mode or 16-sample averaging cyclic reporting mode."]
    #[inline(always)]
    pub fn tsensor_overtemp_pd_thresh(&self) -> TSENSOR_OVERTEMP_PD_THRESH_R {
        TSENSOR_OVERTEMP_PD_THRESH_R::new((self.bits & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bit 10 - Overtemperature power-off protection enable in 16-sample averaging single reporting mode or 16-sample averaging cyclic reporting mode."]
    #[inline(always)]
    pub fn tsensor_overtemp_pd_en(&mut self) -> TSENSOR_OVERTEMP_PD_EN_W {
        TSENSOR_OVERTEMP_PD_EN_W { w: self }
    }
    #[doc = "Bits 0:7 - Overtemperature power-off protection threshold in 16-sample averaging single reporting mode or 16-sample averaging cyclic reporting mode."]
    #[inline(always)]
    pub fn tsensor_overtemp_pd_thresh(&mut self) -> TSENSOR_OVERTEMP_PD_THRESH_W {
        TSENSOR_OVERTEMP_PD_THRESH_W { w: self }
    }
    #[doc = "Writes raw bits to the register."]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u16) -> &mut Self {
        self.0.bits(bits);
        self
    }
}
#[doc = "TSENSOR_OVER_TEMP_PD is the TSensor overtemperature power-off control register.\n\nThis register you can [`read`](crate::generic::Reg::read), [`write_with_zero`](crate::generic::Reg::write_with_zero), [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`modify`](crate::generic::Reg::modify). See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [tsensor_over_temp_pd](index.html) module"]
pub struct TSENSOR_OVER_TEMP_PD_SPEC;
impl crate::RegisterSpec for TSENSOR_OVER_TEMP_PD_SPEC {
    type Ux = u16;
}
#[doc = "`read()` method returns [tsensor_over_temp_pd::R](R) reader structure"]
impl crate::Readable for TSENSOR_OVER_TEMP_PD_SPEC {
    type Reader = R;
}
#[doc = "`write(|w| ..)` method takes [tsensor_over_temp_pd::W](W) writer structure"]
impl crate::Writable for TSENSOR_OVER_TEMP_PD_SPEC {
    type Writer = W;
}
#[doc = "`reset()` method sets TSENSOR_OVER_TEMP_PD to value 0xff"]
impl crate::Resettable for TSENSOR_OVER_TEMP_PD_SPEC {
    #[inline(always)]
    fn reset_value() -> Self::Ux {
        0xff
    }
}
