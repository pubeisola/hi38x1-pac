#[doc = "Register `eoi` reader"]
pub struct R(crate::R<EOI_SPEC>);
impl core::ops::Deref for R {
    type Target = crate::R<EOI_SPEC>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl From<crate::R<EOI_SPEC>> for R {
    #[inline(always)]
    fn from(reader: crate::R<EOI_SPEC>) -> Self {
        R(reader)
    }
}
#[doc = "Field `timer_eoi` reader - Read this register to clear timer interrupt flag."]
pub struct TIMER_EOI_R(crate::FieldReader<bool, bool>);
impl TIMER_EOI_R {
    pub(crate) fn new(bits: bool) -> Self {
        TIMER_EOI_R(crate::FieldReader::new(bits))
    }
}
impl core::ops::Deref for TIMER_EOI_R {
    type Target = crate::FieldReader<bool, bool>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl R {
    #[doc = "Bit 0 - Read this register to clear timer interrupt flag."]
    #[inline(always)]
    pub fn timer_eoi(&self) -> TIMER_EOI_R {
        TIMER_EOI_R::new((self.bits & 0x01) != 0)
    }
}
#[doc = "TIMER_EOI is the timer interrupt clear register\n\nThis register you can [`read`](crate::generic::Reg::read). See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [eoi](index.html) module"]
pub struct EOI_SPEC;
impl crate::RegisterSpec for EOI_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [eoi::R](R) reader structure"]
impl crate::Readable for EOI_SPEC {
    type Reader = R;
}
#[doc = "`reset()` method sets eoi to value 0"]
impl crate::Resettable for EOI_SPEC {
    #[inline(always)]
    fn reset_value() -> Self::Ux {
        0
    }
}
