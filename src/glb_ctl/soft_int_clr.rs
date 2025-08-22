#[doc = "Register `soft_int_clr` writer"]
pub struct W(crate::W<SOFT_INT_CLR_SPEC>);
impl core::ops::Deref for W {
    type Target = crate::W<SOFT_INT_CLR_SPEC>;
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
impl From<crate::W<SOFT_INT_CLR_SPEC>> for W {
    #[inline(always)]
    fn from(writer: crate::W<SOFT_INT_CLR_SPEC>) -> Self {
        W(writer)
    }
}
#[doc = "Software interrupt clear"]
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SOFT_INT_CLR_AW {
    #[doc = "1: The interrupt is cleared."]
    CLEAR = 1,
}
impl From<SOFT_INT_CLR_AW> for bool {
    #[inline(always)]
    fn from(variant: SOFT_INT_CLR_AW) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Fields `soft_int(0-3)_clr` writer - Software interrupt clear"]
pub struct SOFT_INT_CLR_W<'a> {
    w: &'a mut W,
    offset: usize,
}
impl<'a> SOFT_INT_CLR_W<'a> {
    #[doc = r"Writes `variant` to the field"]
    #[inline(always)]
    pub fn variant(self, variant: SOFT_INT_CLR_AW) -> &'a mut W {
        self.bit(variant.into())
    }
    #[doc = "The interrupt is cleared."]
    #[inline(always)]
    pub fn clear(self) -> &'a mut W {
        self.variant(SOFT_INT_CLR_AW::CLEAR)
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
impl W {
    #[doc = "Software interrupt clear"]
    #[inline(always)]
    pub unsafe fn soft_int_clr(&mut self, n: usize) -> SOFT_INT_CLR_W {
        SOFT_INT_CLR_W { w: self, offset: n }
    }
    #[doc = "Bit 0 - Software interrupt clear"]
    #[inline(always)]
    pub fn soft_int0_clr(&mut self) -> SOFT_INT_CLR_W {
        SOFT_INT_CLR_W { w: self, offset: 0 }
    }
    #[doc = "Bit 1 - Software interrupt clear"]
    #[inline(always)]
    pub fn soft_int1_clr(&mut self) -> SOFT_INT_CLR_W {
        SOFT_INT_CLR_W { w: self, offset: 1 }
    }
    #[doc = "Bit 2 - Software interrupt clear"]
    #[inline(always)]
    pub fn soft_int2_clr(&mut self) -> SOFT_INT_CLR_W {
        SOFT_INT_CLR_W { w: self, offset: 2 }
    }
    #[doc = "Bit 3 - Software interrupt clear"]
    #[inline(always)]
    pub fn soft_int3_clr(&mut self) -> SOFT_INT_CLR_W {
        SOFT_INT_CLR_W { w: self, offset: 3 }
    }
    #[doc = "Writes raw bits to the register."]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.0.bits(bits);
        self
    }
}
#[doc = "Software interrupt clear register\n\nThis register you can [`write_with_zero`](crate::generic::Reg::write_with_zero). See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [soft_int_clr](index.html) module"]
pub struct SOFT_INT_CLR_SPEC;
impl crate::RegisterSpec for SOFT_INT_CLR_SPEC {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [soft_int_clr::W](W) writer structure"]
impl crate::Writable for SOFT_INT_CLR_SPEC {
    type Writer = W;
}
