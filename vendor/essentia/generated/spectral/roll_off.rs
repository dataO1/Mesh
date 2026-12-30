/// This algorithm computes the roll-off frequency of a spectrum. The roll-off
/// frequency is defined as the frequency under which some percentage (cutoff) of
/// the total energy of the spectrum is contained. The roll-off frequency can be
/// used to distinguish between harmonic (below roll-off) and noisy sounds (above
/// roll-off).
///
/// An exception is thrown if the input audio spectrum is smaller than 2.
/// References:
///   [1] G. Peeters, "A large set of audio features for sound description
///   (similarity and classification) in the CUIDADO project," CUIDADO I.S.T.
///   Project Report, 2004
#[allow(dead_code)]
pub struct RollOff<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> RollOff<'a, crate::Initialized> {
    /// Sets the `sampleRate` parameter.
    ///
    /// the sampling rate of the audio signal (used to normalize rollOff) [Hz]
    pub fn sample_rate(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("sampleRate", value)?;
        Ok(self)
    }
    /// Sets the `cutoff` parameter.
    ///
    /// the ratio of total energy to attain before yielding the roll-off frequency
    pub fn cutoff(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("cutoff", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<RollOff<'a, crate::Configured>, crate::algorithm::ConfigurationError> {
        Ok(RollOff {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> RollOff<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `spectrum`: the input audio spectrum (must have more than one elements)
    pub fn compute(
        &mut self,
        spectrum: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<RollOffResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("spectrum", spectrum)?;
        Ok(RollOffResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for RollOff<'a, crate::Initialized> {
    type Output = RollOff<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("RollOff")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct RollOffResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> RollOffResult<'algorithm, 'result> {
    /// Get the `rollOff` output from the computation result.
    ///
    /// # Description
    ///
    /// the roll-off frequency [Hz]
    pub fn roll_off(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("rollOff")?)
    }
}
