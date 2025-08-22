#[doc = "Register `PERI_PMC22` reader"]
pub struct R(crate::R<PERI_PMC22_SPEC>);
impl core::ops::Deref for R {
    type Target = crate::R<PERI_PMC22_SPEC>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl From<crate::R<PERI_PMC22_SPEC>> for R {
    #[inline(always)]
    fn from(reader: crate::R<PERI_PMC22_SPEC>) -> Self {
        R(reader)
    }
}
#[doc = "Register `PERI_PMC22` writer"]
pub struct W(crate::W<PERI_PMC22_SPEC>);
impl core::ops::Deref for W {
    type Target = crate::W<PERI_PMC22_SPEC>;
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
impl From<crate::W<PERI_PMC22_SPEC>> for W {
    #[inline(always)]
    fn from(writer: crate::W<PERI_PMC22_SPEC>) -> Self {
        W(writer)
    }
}
#[doc = "HPM0 reset request enable.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum HPM0_RST_REQ_A {
    #[doc = "0: disabled."]
    DISABLED = 0,
    #[doc = "1: enabled."]
    ENABLED = 1,
}
impl From<HPM0_RST_REQ_A> for bool {
    #[inline(always)]
    fn from(variant: HPM0_RST_REQ_A) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `hpm0_rst_req` reader - HPM0 reset request enable."]
pub struct HPM0_RST_REQ_R(crate::FieldReader<bool, HPM0_RST_REQ_A>);
impl HPM0_RST_REQ_R {
    pub(crate) fn new(bits: bool) -> Self {
        HPM0_RST_REQ_R(crate::FieldReader::new(bits))
    }
    #[doc = r"Get enumerated values variant"]
    #[inline(always)]
    pub fn variant(&self) -> HPM0_RST_REQ_A {
        match self.bits {
            false => HPM0_RST_REQ_A::DISABLED,
            true => HPM0_RST_REQ_A::ENABLED,
        }
    }
    #[doc = "Checks if the value of the field is `DISABLED`"]
    #[inline(always)]
    pub fn is_disabled(&self) -> bool {
        **self == HPM0_RST_REQ_A::DISABLED
    }
    #[doc = "Checks if the value of the field is `ENABLED`"]
    #[inline(always)]
    pub fn is_enabled(&self) -> bool {
        **self == HPM0_RST_REQ_A::ENABLED
    }
}
impl core::ops::Deref for HPM0_RST_REQ_R {
    type Target = crate::FieldReader<bool, HPM0_RST_REQ_A>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
#[doc = "Field `hpm0_rst_req` writer - HPM0 reset request enable."]
pub struct HPM0_RST_REQ_W<'a> {
    w: &'a mut W,
}
impl<'a> HPM0_RST_REQ_W<'a> {
    #[doc = r"Writes `variant` to the field"]
    #[inline(always)]
    pub fn variant(self, variant: HPM0_RST_REQ_A) -> &'a mut W {
        self.bit(variant.into())
    }
    #[doc = "disabled."]
    #[inline(always)]
    pub fn disabled(self) -> &'a mut W {
        self.variant(HPM0_RST_REQ_A::DISABLED)
    }
    #[doc = "enabled."]
    #[inline(always)]
    pub fn enabled(self) -> &'a mut W {
        self.variant(HPM0_RST_REQ_A::ENABLED)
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
        self.w.bits = (self.w.bits & !(0x01 << 27)) | ((value as u32 & 0x01) << 27);
        self.w
    }
}
#[doc = "HPM0 cyclic monitoring enable.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum HPM0_MONITOR_EN_A {
    #[doc = "0: disabled."]
    DISABLE = 0,
    #[doc = "1: enabled."]
    ENABLED = 1,
}
impl From<HPM0_MONITOR_EN_A> for bool {
    #[inline(always)]
    fn from(variant: HPM0_MONITOR_EN_A) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `hpm0_monitor_en` reader - HPM0 cyclic monitoring enable."]
pub struct HPM0_MONITOR_EN_R(crate::FieldReader<bool, HPM0_MONITOR_EN_A>);
impl HPM0_MONITOR_EN_R {
    pub(crate) fn new(bits: bool) -> Self {
        HPM0_MONITOR_EN_R(crate::FieldReader::new(bits))
    }
    #[doc = r"Get enumerated values variant"]
    #[inline(always)]
    pub fn variant(&self) -> HPM0_MONITOR_EN_A {
        match self.bits {
            false => HPM0_MONITOR_EN_A::DISABLE,
            true => HPM0_MONITOR_EN_A::ENABLED,
        }
    }
    #[doc = "Checks if the value of the field is `DISABLE`"]
    #[inline(always)]
    pub fn is_disable(&self) -> bool {
        **self == HPM0_MONITOR_EN_A::DISABLE
    }
    #[doc = "Checks if the value of the field is `ENABLED`"]
    #[inline(always)]
    pub fn is_enabled(&self) -> bool {
        **self == HPM0_MONITOR_EN_A::ENABLED
    }
}
impl core::ops::Deref for HPM0_MONITOR_EN_R {
    type Target = crate::FieldReader<bool, HPM0_MONITOR_EN_A>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
#[doc = "Field `hpm0_monitor_en` writer - HPM0 cyclic monitoring enable."]
pub struct HPM0_MONITOR_EN_W<'a> {
    w: &'a mut W,
}
impl<'a> HPM0_MONITOR_EN_W<'a> {
    #[doc = r"Writes `variant` to the field"]
    #[inline(always)]
    pub fn variant(self, variant: HPM0_MONITOR_EN_A) -> &'a mut W {
        self.bit(variant.into())
    }
    #[doc = "disabled."]
    #[inline(always)]
    pub fn disable(self) -> &'a mut W {
        self.variant(HPM0_MONITOR_EN_A::DISABLE)
    }
    #[doc = "enabled."]
    #[inline(always)]
    pub fn enabled(self) -> &'a mut W {
        self.variant(HPM0_MONITOR_EN_A::ENABLED)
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
        self.w.bits = (self.w.bits & !(0x01 << 26)) | ((value as u32 & 0x01) << 26);
        self.w
    }
}
#[doc = "Single-time HPM0 enable signal.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum HPM0_BYPASS_A {
    #[doc = "0: The start signal of HPM0 is determined by \\[hpm0_monitor_en\\]."]
    BY_MONITOR = 0,
    #[doc = "1: The start signal of the HPM0 is determined by \\[hpm0_en\\]."]
    BY_PERIPHERAL = 1,
}
impl From<HPM0_BYPASS_A> for bool {
    #[inline(always)]
    fn from(variant: HPM0_BYPASS_A) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `hpm0_bypass` reader - Single-time HPM0 enable signal."]
pub struct HPM0_BYPASS_R(crate::FieldReader<bool, HPM0_BYPASS_A>);
impl HPM0_BYPASS_R {
    pub(crate) fn new(bits: bool) -> Self {
        HPM0_BYPASS_R(crate::FieldReader::new(bits))
    }
    #[doc = r"Get enumerated values variant"]
    #[inline(always)]
    pub fn variant(&self) -> HPM0_BYPASS_A {
        match self.bits {
            false => HPM0_BYPASS_A::BY_MONITOR,
            true => HPM0_BYPASS_A::BY_PERIPHERAL,
        }
    }
    #[doc = "Checks if the value of the field is `BY_MONITOR`"]
    #[inline(always)]
    pub fn is_by_monitor(&self) -> bool {
        **self == HPM0_BYPASS_A::BY_MONITOR
    }
    #[doc = "Checks if the value of the field is `BY_PERIPHERAL`"]
    #[inline(always)]
    pub fn is_by_peripheral(&self) -> bool {
        **self == HPM0_BYPASS_A::BY_PERIPHERAL
    }
}
impl core::ops::Deref for HPM0_BYPASS_R {
    type Target = crate::FieldReader<bool, HPM0_BYPASS_A>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
#[doc = "Field `hpm0_bypass` writer - Single-time HPM0 enable signal."]
pub struct HPM0_BYPASS_W<'a> {
    w: &'a mut W,
}
impl<'a> HPM0_BYPASS_W<'a> {
    #[doc = r"Writes `variant` to the field"]
    #[inline(always)]
    pub fn variant(self, variant: HPM0_BYPASS_A) -> &'a mut W {
        self.bit(variant.into())
    }
    #[doc = "The start signal of HPM0 is determined by \\[hpm0_monitor_en\\]."]
    #[inline(always)]
    pub fn by_monitor(self) -> &'a mut W {
        self.variant(HPM0_BYPASS_A::BY_MONITOR)
    }
    #[doc = "The start signal of the HPM0 is determined by \\[hpm0_en\\]."]
    #[inline(always)]
    pub fn by_peripheral(self) -> &'a mut W {
        self.variant(HPM0_BYPASS_A::BY_PERIPHERAL)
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
        self.w.bits = (self.w.bits & !(0x01 << 25)) | ((value as u32 & 0x01) << 25);
        self.w
    }
}
#[doc = "Single HPM0 measurement enable.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum HPM0_EN_A {
    #[doc = "0: The value is retained 0 before a process is started."]
    RETAINED = 0,
    #[doc = "1: A frequency modulation process is started."]
    STARTED = 1,
}
impl From<HPM0_EN_A> for bool {
    #[inline(always)]
    fn from(variant: HPM0_EN_A) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `hpm0_en` reader - Single HPM0 measurement enable."]
pub struct HPM0_EN_R(crate::FieldReader<bool, HPM0_EN_A>);
impl HPM0_EN_R {
    pub(crate) fn new(bits: bool) -> Self {
        HPM0_EN_R(crate::FieldReader::new(bits))
    }
    #[doc = r"Get enumerated values variant"]
    #[inline(always)]
    pub fn variant(&self) -> HPM0_EN_A {
        match self.bits {
            false => HPM0_EN_A::RETAINED,
            true => HPM0_EN_A::STARTED,
        }
    }
    #[doc = "Checks if the value of the field is `RETAINED`"]
    #[inline(always)]
    pub fn is_retained(&self) -> bool {
        **self == HPM0_EN_A::RETAINED
    }
    #[doc = "Checks if the value of the field is `STARTED`"]
    #[inline(always)]
    pub fn is_started(&self) -> bool {
        **self == HPM0_EN_A::STARTED
    }
}
impl core::ops::Deref for HPM0_EN_R {
    type Target = crate::FieldReader<bool, HPM0_EN_A>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
#[doc = "Field `hpm0_en` writer - Single HPM0 measurement enable."]
pub struct HPM0_EN_W<'a> {
    w: &'a mut W,
}
impl<'a> HPM0_EN_W<'a> {
    #[doc = r"Writes `variant` to the field"]
    #[inline(always)]
    pub fn variant(self, variant: HPM0_EN_A) -> &'a mut W {
        self.bit(variant.into())
    }
    #[doc = "The value is retained 0 before a process is started."]
    #[inline(always)]
    pub fn retained(self) -> &'a mut W {
        self.variant(HPM0_EN_A::RETAINED)
    }
    #[doc = "A frequency modulation process is started."]
    #[inline(always)]
    pub fn started(self) -> &'a mut W {
        self.variant(HPM0_EN_A::STARTED)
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
        self.w.bits = (self.w.bits & !(0x01 << 24)) | ((value as u32 & 0x01) << 24);
        self.w
    }
}
#[doc = "Field `hpm0_offset` reader - Offset after the HPM0 original code word is shifted rightwards."]
pub struct HPM0_OFFSET_R(crate::FieldReader<u16, u16>);
impl HPM0_OFFSET_R {
    pub(crate) fn new(bits: u16) -> Self {
        HPM0_OFFSET_R(crate::FieldReader::new(bits))
    }
}
impl core::ops::Deref for HPM0_OFFSET_R {
    type Target = crate::FieldReader<u16, u16>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
#[doc = "Field `hpm0_offset` writer - Offset after the HPM0 original code word is shifted rightwards."]
pub struct HPM0_OFFSET_W<'a> {
    w: &'a mut W,
}
impl<'a> HPM0_OFFSET_W<'a> {
    #[doc = r"Writes raw bits to the field"]
    #[inline(always)]
    pub unsafe fn bits(self, value: u16) -> &'a mut W {
        self.w.bits = (self.w.bits & !(0x03ff << 12)) | ((value as u32 & 0x03ff) << 12);
        self.w
    }
}
#[doc = "Field `hpm0_shift` reader - Number of right shift bits of the HPM0 original code word."]
pub struct HPM0_SHIFT_R(crate::FieldReader<u8, u8>);
impl HPM0_SHIFT_R {
    pub(crate) fn new(bits: u8) -> Self {
        HPM0_SHIFT_R(crate::FieldReader::new(bits))
    }
}
impl core::ops::Deref for HPM0_SHIFT_R {
    type Target = crate::FieldReader<u8, u8>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
#[doc = "Field `hpm0_shift` writer - Number of right shift bits of the HPM0 original code word."]
pub struct HPM0_SHIFT_W<'a> {
    w: &'a mut W,
}
impl<'a> HPM0_SHIFT_W<'a> {
    #[doc = r"Writes raw bits to the field"]
    #[inline(always)]
    pub unsafe fn bits(self, value: u8) -> &'a mut W {
        self.w.bits = (self.w.bits & !(0x03 << 8)) | ((value as u32 & 0x03) << 8);
        self.w
    }
}
#[doc = "Field `hpm0_div` reader - HPM0 clock divider."]
pub struct HPM0_DIV_R(crate::FieldReader<u8, u8>);
impl HPM0_DIV_R {
    pub(crate) fn new(bits: u8) -> Self {
        HPM0_DIV_R(crate::FieldReader::new(bits))
    }
}
impl core::ops::Deref for HPM0_DIV_R {
    type Target = crate::FieldReader<u8, u8>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
#[doc = "Field `hpm0_div` writer - HPM0 clock divider."]
pub struct HPM0_DIV_W<'a> {
    w: &'a mut W,
}
impl<'a> HPM0_DIV_W<'a> {
    #[doc = r"Writes raw bits to the field"]
    #[inline(always)]
    pub unsafe fn bits(self, value: u8) -> &'a mut W {
        self.w.bits = (self.w.bits & !0x1f) | (value as u32 & 0x1f);
        self.w
    }
}
impl R {
    #[doc = "Bit 27 - HPM0 reset request enable."]
    #[inline(always)]
    pub fn hpm0_rst_req(&self) -> HPM0_RST_REQ_R {
        HPM0_RST_REQ_R::new(((self.bits >> 27) & 0x01) != 0)
    }
    #[doc = "Bit 26 - HPM0 cyclic monitoring enable."]
    #[inline(always)]
    pub fn hpm0_monitor_en(&self) -> HPM0_MONITOR_EN_R {
        HPM0_MONITOR_EN_R::new(((self.bits >> 26) & 0x01) != 0)
    }
    #[doc = "Bit 25 - Single-time HPM0 enable signal."]
    #[inline(always)]
    pub fn hpm0_bypass(&self) -> HPM0_BYPASS_R {
        HPM0_BYPASS_R::new(((self.bits >> 25) & 0x01) != 0)
    }
    #[doc = "Bit 24 - Single HPM0 measurement enable."]
    #[inline(always)]
    pub fn hpm0_en(&self) -> HPM0_EN_R {
        HPM0_EN_R::new(((self.bits >> 24) & 0x01) != 0)
    }
    #[doc = "Bits 12:21 - Offset after the HPM0 original code word is shifted rightwards."]
    #[inline(always)]
    pub fn hpm0_offset(&self) -> HPM0_OFFSET_R {
        HPM0_OFFSET_R::new(((self.bits >> 12) & 0x03ff) as u16)
    }
    #[doc = "Bits 8:9 - Number of right shift bits of the HPM0 original code word."]
    #[inline(always)]
    pub fn hpm0_shift(&self) -> HPM0_SHIFT_R {
        HPM0_SHIFT_R::new(((self.bits >> 8) & 0x03) as u8)
    }
    #[doc = "Bits 0:4 - HPM0 clock divider."]
    #[inline(always)]
    pub fn hpm0_div(&self) -> HPM0_DIV_R {
        HPM0_DIV_R::new((self.bits & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Bit 27 - HPM0 reset request enable."]
    #[inline(always)]
    pub fn hpm0_rst_req(&mut self) -> HPM0_RST_REQ_W {
        HPM0_RST_REQ_W { w: self }
    }
    #[doc = "Bit 26 - HPM0 cyclic monitoring enable."]
    #[inline(always)]
    pub fn hpm0_monitor_en(&mut self) -> HPM0_MONITOR_EN_W {
        HPM0_MONITOR_EN_W { w: self }
    }
    #[doc = "Bit 25 - Single-time HPM0 enable signal."]
    #[inline(always)]
    pub fn hpm0_bypass(&mut self) -> HPM0_BYPASS_W {
        HPM0_BYPASS_W { w: self }
    }
    #[doc = "Bit 24 - Single HPM0 measurement enable."]
    #[inline(always)]
    pub fn hpm0_en(&mut self) -> HPM0_EN_W {
        HPM0_EN_W { w: self }
    }
    #[doc = "Bits 12:21 - Offset after the HPM0 original code word is shifted rightwards."]
    #[inline(always)]
    pub fn hpm0_offset(&mut self) -> HPM0_OFFSET_W {
        HPM0_OFFSET_W { w: self }
    }
    #[doc = "Bits 8:9 - Number of right shift bits of the HPM0 original code word."]
    #[inline(always)]
    pub fn hpm0_shift(&mut self) -> HPM0_SHIFT_W {
        HPM0_SHIFT_W { w: self }
    }
    #[doc = "Bits 0:4 - HPM0 clock divider."]
    #[inline(always)]
    pub fn hpm0_div(&mut self) -> HPM0_DIV_W {
        HPM0_DIV_W { w: self }
    }
    #[doc = "Writes raw bits to the register."]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.0.bits(bits);
        self
    }
}
#[doc = "PERI_PMC22 is the HPM0 clock and soft reset control register.\n\nThis register you can [`read`](crate::generic::Reg::read), [`write_with_zero`](crate::generic::Reg::write_with_zero), [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`modify`](crate::generic::Reg::modify). See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [peri_pmc22](index.html) module"]
pub struct PERI_PMC22_SPEC;
impl crate::RegisterSpec for PERI_PMC22_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [peri_pmc22::R](R) reader structure"]
impl crate::Readable for PERI_PMC22_SPEC {
    type Reader = R;
}
#[doc = "`write(|w| ..)` method takes [peri_pmc22::W](W) writer structure"]
impl crate::Writable for PERI_PMC22_SPEC {
    type Writer = W;
}
#[doc = "`reset()` method sets PERI_PMC22 to value 0x0a"]
impl crate::Resettable for PERI_PMC22_SPEC {
    #[inline(always)]
    fn reset_value() -> Self::Ux {
        0x0a
    }
}
