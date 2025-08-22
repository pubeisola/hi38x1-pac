#[doc = "Register `PERI_PMC33` reader"]
pub struct R(crate::R<PERI_PMC33_SPEC>);
impl core::ops::Deref for R {
    type Target = crate::R<PERI_PMC33_SPEC>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl From<crate::R<PERI_PMC33_SPEC>> for R {
    #[inline(always)]
    fn from(reader: crate::R<PERI_PMC33_SPEC>) -> Self {
        R(reader)
    }
}
#[doc = "Register `PERI_PMC33` writer"]
pub struct W(crate::W<PERI_PMC33_SPEC>);
impl core::ops::Deref for W {
    type Target = crate::W<PERI_PMC33_SPEC>;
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
impl From<crate::W<PERI_PMC33_SPEC>> for W {
    #[inline(always)]
    fn from(writer: crate::W<PERI_PMC33_SPEC>) -> Self {
        W(writer)
    }
}
#[doc = "Field `hpm2_monitor_period` reader - HPM2 cyclic monitoring period."]
pub struct HPM2_MONITOR_PERIOD_R(crate::FieldReader<u8, u8>);
impl HPM2_MONITOR_PERIOD_R {
    pub(crate) fn new(bits: u8) -> Self {
        HPM2_MONITOR_PERIOD_R(crate::FieldReader::new(bits))
    }
}
impl core::ops::Deref for HPM2_MONITOR_PERIOD_R {
    type Target = crate::FieldReader<u8, u8>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
#[doc = "Field `hpm2_monitor_period` writer - HPM2 cyclic monitoring period."]
pub struct HPM2_MONITOR_PERIOD_W<'a> {
    w: &'a mut W,
}
impl<'a> HPM2_MONITOR_PERIOD_W<'a> {
    #[doc = r"Writes raw bits to the field"]
    #[inline(always)]
    pub unsafe fn bits(self, value: u8) -> &'a mut W {
        self.w.bits = (self.w.bits & !(0xff << 24)) | ((value as u32 & 0xff) << 24);
        self.w
    }
}
#[doc = "Field `hpm2_lowlimit` reader - Lower limit of the HPM2 original code pattern."]
pub struct HPM2_LOWLIMIT_R(crate::FieldReader<u16, u16>);
impl HPM2_LOWLIMIT_R {
    pub(crate) fn new(bits: u16) -> Self {
        HPM2_LOWLIMIT_R(crate::FieldReader::new(bits))
    }
}
impl core::ops::Deref for HPM2_LOWLIMIT_R {
    type Target = crate::FieldReader<u16, u16>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
#[doc = "Field `hpm2_lowlimit` writer - Lower limit of the HPM2 original code pattern."]
pub struct HPM2_LOWLIMIT_W<'a> {
    w: &'a mut W,
}
impl<'a> HPM2_LOWLIMIT_W<'a> {
    #[doc = r"Writes raw bits to the field"]
    #[inline(always)]
    pub unsafe fn bits(self, value: u16) -> &'a mut W {
        self.w.bits = (self.w.bits & !(0x03ff << 12)) | ((value as u32 & 0x03ff) << 12);
        self.w
    }
}
#[doc = "Field `hpm2_uplimit` reader - Upper limit of the HPM2 original code pattern."]
pub struct HPM2_UPLIMIT_R(crate::FieldReader<u16, u16>);
impl HPM2_UPLIMIT_R {
    pub(crate) fn new(bits: u16) -> Self {
        HPM2_UPLIMIT_R(crate::FieldReader::new(bits))
    }
}
impl core::ops::Deref for HPM2_UPLIMIT_R {
    type Target = crate::FieldReader<u16, u16>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
#[doc = "Field `hpm2_uplimit` writer - Upper limit of the HPM2 original code pattern."]
pub struct HPM2_UPLIMIT_W<'a> {
    w: &'a mut W,
}
impl<'a> HPM2_UPLIMIT_W<'a> {
    #[doc = r"Writes raw bits to the field"]
    #[inline(always)]
    pub unsafe fn bits(self, value: u16) -> &'a mut W {
        self.w.bits = (self.w.bits & !0x03ff) | (value as u32 & 0x03ff);
        self.w
    }
}
impl R {
    #[doc = "Bits 24:31 - HPM2 cyclic monitoring period."]
    #[inline(always)]
    pub fn hpm2_monitor_period(&self) -> HPM2_MONITOR_PERIOD_R {
        HPM2_MONITOR_PERIOD_R::new(((self.bits >> 24) & 0xff) as u8)
    }
    #[doc = "Bits 12:21 - Lower limit of the HPM2 original code pattern."]
    #[inline(always)]
    pub fn hpm2_lowlimit(&self) -> HPM2_LOWLIMIT_R {
        HPM2_LOWLIMIT_R::new(((self.bits >> 12) & 0x03ff) as u16)
    }
    #[doc = "Bits 0:9 - Upper limit of the HPM2 original code pattern."]
    #[inline(always)]
    pub fn hpm2_uplimit(&self) -> HPM2_UPLIMIT_R {
        HPM2_UPLIMIT_R::new((self.bits & 0x03ff) as u16)
    }
}
impl W {
    #[doc = "Bits 24:31 - HPM2 cyclic monitoring period."]
    #[inline(always)]
    pub fn hpm2_monitor_period(&mut self) -> HPM2_MONITOR_PERIOD_W {
        HPM2_MONITOR_PERIOD_W { w: self }
    }
    #[doc = "Bits 12:21 - Lower limit of the HPM2 original code pattern."]
    #[inline(always)]
    pub fn hpm2_lowlimit(&mut self) -> HPM2_LOWLIMIT_W {
        HPM2_LOWLIMIT_W { w: self }
    }
    #[doc = "Bits 0:9 - Upper limit of the HPM2 original code pattern."]
    #[inline(always)]
    pub fn hpm2_uplimit(&mut self) -> HPM2_UPLIMIT_W {
        HPM2_UPLIMIT_W { w: self }
    }
    #[doc = "Writes raw bits to the register."]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.0.bits(bits);
        self
    }
}
#[doc = "PERI_PMC33 is the HPM2 original code pattern threshold configuration register.\n\nThis register you can [`read`](crate::generic::Reg::read), [`write_with_zero`](crate::generic::Reg::write_with_zero), [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`modify`](crate::generic::Reg::modify). See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [peri_pmc33](index.html) module"]
pub struct PERI_PMC33_SPEC;
impl crate::RegisterSpec for PERI_PMC33_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [peri_pmc33::R](R) reader structure"]
impl crate::Readable for PERI_PMC33_SPEC {
    type Reader = R;
}
#[doc = "`write(|w| ..)` method takes [peri_pmc33::W](W) writer structure"]
impl crate::Writable for PERI_PMC33_SPEC {
    type Writer = W;
}
#[doc = "`reset()` method sets PERI_PMC33 to value 0x0100_0000"]
impl crate::Resettable for PERI_PMC33_SPEC {
    #[inline(always)]
    fn reset_value() -> Self::Ux {
        0x0100_0000
    }
}
