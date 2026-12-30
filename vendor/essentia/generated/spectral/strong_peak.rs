/// This algorithm computes the Strong Peak of a spectrum. The Strong Peak is
/// defined as the ratio between the spectrum's maximum peak's magnitude and the
/// "bandwidth" of the peak above a threshold (half its amplitude). This ratio
/// reveals whether the spectrum presents a very "pronounced" maximum peak (i.e.
/// the thinner and the higher the maximum of the spectrum is, the higher the ratio
/// value).
///
/// Note that "bandwidth" is defined as the width of the peak in the log10-frequency
/// domain. This is different than as implemented in [1]. Using the log10-frequency
/// domain allows this algorithm to compare strong peaks at lower frequencies with
/// those from higher frequencies.
///
/// An exception is thrown if the input spectrum contains less than two elements.
///
/// References:
///   [1] F. Gouyon and P. Herrera, "Exploration of techniques for automatic
///   labeling of audio drum tracks instruments,” in MOSART: Workshop on Current
///   Directions in Computer Music, 2001.
#[allow(dead_code)]
pub struct StrongPeak<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> StrongPeak<'a, crate::Initialized> {
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        StrongPeak<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(StrongPeak {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> StrongPeak<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `spectrum`: the input spectrum (must be greater than one element and cannot
    /// contain negative values)
    pub fn compute(
        &mut self,
        spectrum: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<StrongPeakResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("spectrum", spectrum)?;
        Ok(StrongPeakResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for StrongPeak<'a, crate::Initialized> {
    type Output = StrongPeak<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("StrongPeak")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct StrongPeakResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> StrongPeakResult<'algorithm, 'result> {
    /// Get the `strongPeak` output from the computation result.
    ///
    /// # Description
    ///
    /// the Strong Peak ratio
    pub fn strong_peak(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("strongPeak")?)
    }
}
