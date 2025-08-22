#[doc = "Register `PERI_PMC25` reader"]
pub struct R(crate::R<PERI_PMC25_SPEC>);
impl core::ops::Deref for R {
    type Target = crate::R<PERI_PMC25_SPEC>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl From<crate::R<PERI_PMC25_SPEC>> for R {
    #[inline(always)]
    fn from(reader: crate::R<PERI_PMC25_SPEC>) -> Self {
        R(reader)
    }
}
#[doc = "Register `PERI_PMC25` writer"]
pub struct W(crate::W<PERI_PMC25_SPEC>);
impl core::ops::Deref for W {
    type Target = crate::W<PERI_PMC25_SPEC>;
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
impl From<crate::W<PERI_PMC25_SPEC>> for W {
    #[inline(always)]
    fn from(writer: crate::W<PERI_PMC25_SPEC>) -> Self {
        W(writer)
    }
}
#[doc = "Field `hpm0_monitor_period` reader - HPM0 cyclic monitoring period."]
pub struct HPM0_MONITOR_PERIOD_R(crate::FieldReader<u8, u8>);
impl HPM0_MONITOR_PERIOD_R {
    pub(crate) fn new(bits: u8) -> Self {
        HPM0_MONITOR_PERIOD_R(crate::FieldReader::new(bits))
    }
}
impl core::ops::Deref for HPM0_MONITOR_PERIOD_R {
    type Target = crate::FieldReader<u8, u8>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
#[doc = "Field `hpm0_monitor_period` writer - HPM0 cyclic monitoring period."]
pub struct HPM0_MONITOR_PERIOD_W<'a> {
    w: &'a mut W,
}
impl<'a> HPM0_MONITOR_PERIOD_W<'a> {
    #[doc = r"Writes raw bits to the field"]
    #[inline(always)]
    pub unsafe fn bits(self, value: u8) -> &'a mut W {
        self.w.bits = (self.w.bits & !(0xff << 24)) | ((value as u32 & 0xff) << 24);
        self.w
    }
}
#[doc = "Field `hpm0_lowlimit` reader - Lower limit of the HPM0 original code pattern."]
pub struct HPM0_LOWLIMIT_R(crate::FieldReader<u16, u16>);
impl HPM0_LOWLIMIT_R {
    pub(crate) fn new(bits: u16) -> Self {
        HPM0_LOWLIMIT_R(crate::FieldReader::new(bits))
    }
}
impl core::ops::Deref for HPM0_LOWLIMIT_R {
    type Target = crate::FieldReader<u16, u16>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
#[doc = "Field `hpm0_lowlimit` writer - Lower limit of the HPM0 original code pattern."]
pub struct HPM0_LOWLIMIT_W<'a> {
    w: &'a mut W,
}
impl<'a> HPM0_LOWLIMIT_W<'a> {
    #[doc = r"Writes raw bits to the field"]
    #[inline(always)]
    pub unsafe fn bits(self, value: u16) -> &'a mut W {
        self.w.bits = (self.w.bits & !(0x07ff << 12)) | ((value as u32 & 0x07ff) << 12);
        self.w
    }
}
#[doc = "Field `hpm0_uplimit` reader - Upper limit of the HPM0 original code pattern."]
pub struct HPM0_UPLIMIT_R(crate::FieldReader<u16, u16>);
impl HPM0_UPLIMIT_R {
    pub(crate) fn new(bits: u16) -> Self {
        HPM0_UPLIMIT_R(crate::FieldReader::new(bits))
    }
}
impl core::ops::Deref for HPM0_UPLIMIT_R {
    type Target = crate::FieldReader<u16, u16>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
#[doc = "Field `hpm0_uplimit` writer - Upper limit of the HPM0 original code pattern."]
pub struct HPM0_UPLIMIT_W<'a> {
    w: &'a mut W,
}
impl<'a> HPM0_UPLIMIT_W<'a> {
    #[doc = r"Writes raw bits to the field"]
    #[inline(always)]
    pub unsafe fn bits(self, value: u16) -> &'a mut W {
        self.w.bits = (self.w.bits & !0x03ff) | (value as u32 & 0x03ff);
        self.w
    }
}
impl R {
    #[doc = "Bits 24:31 - HPM0 cyclic monitoring period."]
    #[inline(always)]
    pub fn hpm0_monitor_period(&self) -> HPM0_MONITOR_PERIOD_R {
        HPM0_MONITOR_PERIOD_R::new(((self.bits >> 24) & 0xff) as u8)
    }
    #[doc = "Bits 12:22 - Lower limit of the HPM0 original code pattern."]
    #[inline(always)]
    pub fn hpm0_lowlimit(&self) -> HPM0_LOWLIMIT_R {
        HPM0_LOWLIMIT_R::new(((self.bits >> 12) & 0x07ff) as u16)
    }
    #[doc = "Bits 0:9 - Upper limit of the HPM0 original code pattern."]
    #[inline(always)]
    pub fn hpm0_uplimit(&self) -> HPM0_UPLIMIT_R {
        HPM0_UPLIMIT_R::new((self.bits & 0x03ff) as u16)
    }
}
impl W {
    #[doc = "Bits 24:31 - HPM0 cyclic monitoring period."]
    #[inline(always)]
    pub fn hpm0_monitor_period(&mut self) -> HPM0_MONITOR_PERIOD_W {
        HPM0_MONITOR_PERIOD_W { w: self }
    }
    #[doc = "Bits 12:22 - Lower limit of the HPM0 original code pattern."]
    #[inline(always)]
    pub fn hpm0_lowlimit(&mut self) -> HPM0_LOWLIMIT_W {
        HPM0_LOWLIMIT_W { w: self }
    }
    #[doc = "Bits 0:9 - Upper limit of the HPM0 original code pattern."]
    #[inline(always)]
    pub fn hpm0_uplimit(&mut self) -> HPM0_UPLIMIT_W {
        HPM0_UPLIMIT_W { w: self }
    }
    #[doc = "Writes raw bits to the register."]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.0.bits(bits);
        self
    }
}
#[doc = "PERI_PMC25 is the HPM0 original code pattern threshold configuration register.\n\nThis register you can [`read`](crate::generic::Reg::read), [`write_with_zero`](crate::generic::Reg::write_with_zero), [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`modify`](crate::generic::Reg::modify). See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [peri_pmc25](index.html) module"]
pub struct PERI_PMC25_SPEC;
impl crate::RegisterSpec for PERI_PMC25_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [peri_pmc25::R](R) reader structure"]
impl crate::Readable for PERI_PMC25_SPEC {
    type Reader = R;
}
#[doc = "`write(|w| ..)` method takes [peri_pmc25::W](W) writer structure"]
impl crate::Writable for PERI_PMC25_SPEC {
    type Writer = W;
}
#[doc = "`reset()` method sets PERI_PMC25 to value 0x0100_0000"]
impl crate::Resettable for PERI_PMC25_SPEC {
    #[inline(always)]
    fn reset_value() -> Self::Ux {
        0x0100_0000
    }
}
