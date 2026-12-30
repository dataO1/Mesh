/// This algorithm estimates the tuning frequency give a sequence/set of spectral
/// peaks. The result is the tuning frequency in Hz, and its distance from 440Hz
/// in cents. This version is slightly adapted from the original algorithm [1], but
/// gives the same results.
///
/// Input vectors should have the same size, otherwise an exception is thrown. This
/// algorithm should be given the outputs of the spectral peaks algorithm.
///
/// Application: Western vs non-western music classification, key estimation, HPCP
/// computation, tonal similarity.
/// References:
///   [1] E. Gómez, "Key estimation from polyphonic audio," in Music Information
///   Retrieval Evaluation Exchange (MIREX’05), 2005.
#[allow(dead_code)]
pub struct TuningFrequency<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> TuningFrequency<'a, crate::Initialized> {
    /// Sets the `resolution` parameter.
    ///
    /// resolution in cents (logarithmic scale, 100 cents = 1 semitone) for tuning
    /// frequency determination
    pub fn resolution(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("resolution", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        TuningFrequency<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(TuningFrequency {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> TuningFrequency<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `magnitudes`: the magnitudes of the spectral peaks
    /// * `frequencies`: the frequencies of the spectral peaks [Hz]
    pub fn compute(
        &mut self,
        magnitudes: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
        frequencies: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<TuningFrequencyResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("magnitudes", magnitudes)?;
        self.algorithm.set_input("frequencies", frequencies)?;
        Ok(TuningFrequencyResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for TuningFrequency<'a, crate::Initialized> {
    type Output = TuningFrequency<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("TuningFrequency")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct TuningFrequencyResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> TuningFrequencyResult<'algorithm, 'result> {
    /// Get the `tuningCents` output from the computation result.
    ///
    /// # Description
    ///
    /// the deviation from 440 Hz (between -35 to 65 cents)
    pub fn tuning_cents(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("tuningCents")?)
    }
    /// Get the `tuningFrequency` output from the computation result.
    ///
    /// # Description
    ///
    /// the tuning frequency [Hz]
    pub fn tuning_frequency(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("tuningFrequency")?)
    }
}
