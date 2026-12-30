/// This algorithm computes two descriptors that are based on the derivative of a
/// signal envelope.
///
/// The first descriptor is calculated after the maximum value of the input
/// signal occurred. It is the average of the signal's derivative weighted by its
/// amplitude. This coefficient helps discriminating impulsive sounds, which have a
/// steep release phase, from non-impulsive sounds. The smaller the value the more
/// impulsive.
///
/// The second descriptor is the maximum derivative, before the maximum value of
/// the input signal occurred. This coefficient helps discriminating sounds that
/// have a smooth attack phase, and therefore a smaller value than sounds with a
/// fast attack.
///
/// This algorithm is meant to be fed by the outputs of the Envelope algorithm. If
/// used in streaming mode, RealAccumulator should be connected in between.
/// An exception is thrown if the input signal is empty.
#[allow(dead_code)]
pub struct DerivativeSfx<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> DerivativeSfx<'a, crate::Initialized> {
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        DerivativeSfx<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(DerivativeSfx {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> DerivativeSfx<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `envelope`: the envelope of the signal
    pub fn compute(
        &mut self,
        envelope: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<DerivativeSfxResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("envelope", envelope)?;
        Ok(DerivativeSfxResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for DerivativeSfx<'a, crate::Initialized> {
    type Output = DerivativeSfx<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("DerivativeSFX")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct DerivativeSfxResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> DerivativeSfxResult<'algorithm, 'result> {
    /// Get the `maxDerBeforeMax` output from the computation result.
    ///
    /// # Description
    ///
    /// the maximum derivative before the maximum amplitude
    pub fn max_der_before_max(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("maxDerBeforeMax")?)
    }
    /// Get the `derAvAfterMax` output from the computation result.
    ///
    /// # Description
    ///
    /// the weighted average of the derivative after the maximum amplitude
    pub fn der_av_after_max(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("derAvAfterMax")?)
    }
}
