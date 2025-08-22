#[doc = "Register `soft_int_en` reader"]
pub struct R(crate::R<SOFT_INT_EN_SPEC>);
impl core::ops::Deref for R {
    type Target = crate::R<SOFT_INT_EN_SPEC>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl From<crate::R<SOFT_INT_EN_SPEC>> for R {
    #[inline(always)]
    fn from(reader: crate::R<SOFT_INT_EN_SPEC>) -> Self {
        R(reader)
    }
}
#[doc = "Register `soft_int_en` writer"]
pub struct W(crate::W<SOFT_INT_EN_SPEC>);
impl core::ops::Deref for W {
    type Target = crate::W<SOFT_INT_EN_SPEC>;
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
impl From<crate::W<SOFT_INT_EN_SPEC>> for W {
    #[inline(always)]
    fn from(writer: crate::W<SOFT_INT_EN_SPEC>) -> Self {
        W(writer)
    }
}
#[doc = "Software interrupt enable"]
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SOFT_INT_EN_A {
    #[doc = "0: Software interrupt is disabled."]
    DISABLED = 0,
    #[doc = "1: Software interrupt is enabled."]
    ENABLED = 1,
}
impl From<SOFT_INT_EN_A> for bool {
    #[inline(always)]
    fn from(variant: SOFT_INT_EN_A) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Fields `soft_int(0-3)_en` reader - Software interrupt enable"]
pub struct SOFT_INT_EN_R(crate::FieldReader<bool, SOFT_INT_EN_A>);
impl SOFT_INT_EN_R {
    pub(crate) fn new(bits: bool) -> Self {
        SOFT_INT_EN_R(crate::FieldReader::new(bits))
    }
    #[doc = r"Get enumerated values variant"]
    #[inline(always)]
    pub fn variant(&self) -> SOFT_INT_EN_A {
        match self.bits {
            false => SOFT_INT_EN_A::DISABLED,
            true => SOFT_INT_EN_A::ENABLED,
        }
    }
    #[doc = "Checks if the value of the field is `DISABLED`"]
    #[inline(always)]
    pub fn is_disabled(&self) -> bool {
        **self == SOFT_INT_EN_A::DISABLED
    }
    #[doc = "Checks if the value of the field is `ENABLED`"]
    #[inline(always)]
    pub fn is_enabled(&self) -> bool {
        **self == SOFT_INT_EN_A::ENABLED
    }
}
impl core::ops::Deref for SOFT_INT_EN_R {
    type Target = crate::FieldReader<bool, SOFT_INT_EN_A>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
#[doc = "Fields `soft_int(0-3)_en` writer - Software interrupt enable"]
pub struct SOFT_INT_EN_W<'a> {
    w: &'a mut W,
    offset: usize,
}
impl<'a> SOFT_INT_EN_W<'a> {
    #[doc = r"Writes `variant` to the field"]
    #[inline(always)]
    pub fn variant(self, variant: SOFT_INT_EN_A) -> &'a mut W {
        self.bit(variant.into())
    }
    #[doc = "Software interrupt is disabled."]
    #[inline(always)]
    pub fn disabled(self) -> &'a mut W {
        self.variant(SOFT_INT_EN_A::DISABLED)
    }
    #[doc = "Software interrupt is enabled."]
    #[inline(always)]
    pub fn enabled(self) -> &'a mut W {
        self.variant(SOFT_INT_EN_A::ENABLED)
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
        self.w.bits =
            (self.w.bits & !(0x01 << self.offset)) | ((value as u32 & 0x01) << self.offset);
        self.w
    }
}
impl R {
    #[doc = "Software interrupt enable"]
    #[inline(always)]
    pub unsafe fn soft_int_en(&self, n: usize) -> SOFT_INT_EN_R {
        SOFT_INT_EN_R::new(((self.bits >> n) & 0x01) != 0)
    }
    #[doc = "Bit 0 - Software interrupt enable"]
    #[inline(always)]
    pub fn soft_int0_en(&self) -> SOFT_INT_EN_R {
        SOFT_INT_EN_R::new((self.bits & 0x01) != 0)
    }
    #[doc = "Bit 1 - Software interrupt enable"]
    #[inline(always)]
    pub fn soft_int1_en(&self) -> SOFT_INT_EN_R {
        SOFT_INT_EN_R::new(((self.bits >> 1) & 0x01) != 0)
    }
    #[doc = "Bit 2 - Software interrupt enable"]
    #[inline(always)]
    pub fn soft_int2_en(&self) -> SOFT_INT_EN_R {
        SOFT_INT_EN_R::new(((self.bits >> 2) & 0x01) != 0)
    }
    #[doc = "Bit 3 - Software interrupt enable"]
    #[inline(always)]
    pub fn soft_int3_en(&self) -> SOFT_INT_EN_R {
        SOFT_INT_EN_R::new(((self.bits >> 3) & 0x01) != 0)
    }
}
impl W {
    #[doc = "Software interrupt enable"]
    #[inline(always)]
    pub unsafe fn soft_int_en(&mut self, n: usize) -> SOFT_INT_EN_W {
        SOFT_INT_EN_W { w: self, offset: n }
    }
    #[doc = "Bit 0 - Software interrupt enable"]
    #[inline(always)]
    pub fn soft_int0_en(&mut self) -> SOFT_INT_EN_W {
        SOFT_INT_EN_W { w: self, offset: 0 }
    }
    #[doc = "Bit 1 - Software interrupt enable"]
    #[inline(always)]
    pub fn soft_int1_en(&mut self) -> SOFT_INT_EN_W {
        SOFT_INT_EN_W { w: self, offset: 1 }
    }
    #[doc = "Bit 2 - Software interrupt enable"]
    #[inline(always)]
    pub fn soft_int2_en(&mut self) -> SOFT_INT_EN_W {
        SOFT_INT_EN_W { w: self, offset: 2 }
    }
    #[doc = "Bit 3 - Software interrupt enable"]
    #[inline(always)]
    pub fn soft_int3_en(&mut self) -> SOFT_INT_EN_W {
        SOFT_INT_EN_W { w: self, offset: 3 }
    }
    #[doc = "Writes raw bits to the register."]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.0.bits(bits);
        self
    }
}
#[doc = "Software interrupt enable register\n\nThis register you can [`read`](crate::generic::Reg::read), [`write_with_zero`](crate::generic::Reg::write_with_zero), [`modify`](crate::generic::Reg::modify). See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [soft_int_en](index.html) module"]
pub struct SOFT_INT_EN_SPEC;
impl crate::RegisterSpec for SOFT_INT_EN_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [soft_int_en::R](R) reader structure"]
impl crate::Readable for SOFT_INT_EN_SPEC {
    type Reader = R;
}
#[doc = "`write(|w| ..)` method takes [soft_int_en::W](W) writer structure"]
impl crate::Writable for SOFT_INT_EN_SPEC {
    type Writer = W;
}
