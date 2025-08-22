#[doc = "Register `current_value` reader"]
pub struct R(crate::R<CURRENT_VALUE_SPEC>);
impl core::ops::Deref for R {
    type Target = crate::R<CURRENT_VALUE_SPEC>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl From<crate::R<CURRENT_VALUE_SPEC>> for R {
    #[inline(always)]
    fn from(reader: crate::R<CURRENT_VALUE_SPEC>) -> Self {
        R(reader)
    }
}
#[doc = "TIMER_CURRENTVALUE is the timer current value register.\n\nThis register you can [`read`](crate::generic::Reg::read). See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [current_value](index.html) module"]
pub struct CURRENT_VALUE_SPEC;
impl crate::RegisterSpec for CURRENT_VALUE_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [current_value::R](R) reader structure"]
impl crate::Readable for CURRENT_VALUE_SPEC {
    type Reader = R;
}
#[doc = "`reset()` method sets current_value to value 0"]
impl crate::Resettable for CURRENT_VALUE_SPEC {
    #[inline(always)]
    fn reset_value() -> Self::Ux {
        0
    }
}
