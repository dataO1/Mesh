/// This algorithm computes the High Frequency Content of a spectrum. It can be
/// computed according to the following techniques:
///   - 'Masri' (default) which does: sum |X(n)|^2*k,
///   - 'Jensen' which does: sum |X(n)|*k^2
///   - 'Brossier' which does: sum |X(n)|*k
///
/// Exception is thrown for empty input spectra.
///
/// References:
///   [1] P. Masri and A. Bateman, “Improved modelling of attack transients in
///   music analysis-resynthesis,” in Proceedings of the International
///   Computer Music Conference, 1996, pp. 100–103.
///
///   [2] K. Jensen and T. H. Andersen, “Beat estimation on the beat,” in
///   Applications of Signal Processing to Audio and Acoustics, 2003 IEEE
///   Workshop on., 2003, pp. 87–90.
///
///   [3] High frequency content measure - Wikipedia, the free encyclopedia,
///   http://en.wikipedia.org/wiki/High_Frequency_Content_measure
#[allow(dead_code)]
pub struct Hfc<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> Hfc<'a, crate::Initialized> {
    /// Sets the `sampleRate` parameter.
    ///
    /// the sampling rate of the audio signal [Hz]
    pub fn sample_rate(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("sampleRate", value)?;
        Ok(self)
    }
    /// Sets the `type` parameter.
    ///
    /// the type of HFC coefficient to be computed
    pub fn type_(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::String>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("type", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<Hfc<'a, crate::Configured>, crate::algorithm::ConfigurationError> {
        Ok(Hfc {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> Hfc<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `spectrum`: the input audio spectrum
    pub fn compute(
        &mut self,
        spectrum: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<HfcResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("spectrum", spectrum)?;
        Ok(HfcResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for Hfc<'a, crate::Initialized> {
    type Output = Hfc<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("HFC")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct HfcResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> HfcResult<'algorithm, 'result> {
    /// Get the `hfc` output from the computation result.
    ///
    /// # Description
    ///
    /// the high-frequency coefficient
    pub fn hfc(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("hfc")?)
    }
}
