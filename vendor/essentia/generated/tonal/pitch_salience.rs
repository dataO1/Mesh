/// This algorithm computes the pitch salience of a spectrum. The pitch salience
/// is given by the ratio of the highest auto correlation value of the spectrum to
/// the non-shifted auto correlation value. Pitch salience was designed as quick
/// measure of tone sensation. Unpitched sounds (non-musical sound effects) and pure
/// tones have an average pitch salience value close to 0 whereas sounds containing
/// several harmonics in the spectrum tend to have a higher value.
///
/// Note that this algorithm may give better results when used with low sampling
/// rates (i.e. 8000) as the information in the bands musically meaningful will have
/// more relevance.
///
/// This algorithm uses AutoCorrelation on the input "spectrum" and thus inherits
/// its input requirements and exceptions. An exception is thrown at configuration
/// time if "lowBoundary" is larger than "highBoundary" and/or if "highBoundary" is
/// not smaller than half "sampleRate". At computation time, an exception is thrown
/// if the input spectrum is empty. Also note that feeding silence to this algorithm
/// will return zero.
///
/// Application: characterizing percussive sounds.
///
/// References:
///   [1] J. Ricard "Towards computational morphological description of sound.
///   DEA pre-thesis research work, Universitat Pompeu Fabra, Barcelona, 2004.
#[allow(dead_code)]
pub struct PitchSalience<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> PitchSalience<'a, crate::Initialized> {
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
    /// Sets the `highBoundary` parameter.
    ///
    /// until which frequency we are looking for the minimum (must be smaller than half
    /// sampleRate) [Hz]
    pub fn high_boundary(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("highBoundary", value)?;
        Ok(self)
    }
    /// Sets the `lowBoundary` parameter.
    ///
    /// from which frequency we are looking for the maximum (must not be larger than
    /// highBoundary) [Hz]
    pub fn low_boundary(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("lowBoundary", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        PitchSalience<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(PitchSalience {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> PitchSalience<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `spectrum`: the input audio spectrum
    pub fn compute(
        &mut self,
        spectrum: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<PitchSalienceResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("spectrum", spectrum)?;
        Ok(PitchSalienceResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for PitchSalience<'a, crate::Initialized> {
    type Output = PitchSalience<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("PitchSalience")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct PitchSalienceResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> PitchSalienceResult<'algorithm, 'result> {
    /// Get the `pitchSalience` output from the computation result.
    ///
    /// # Description
    ///
    /// the pitch salience (normalized from 0 to 1)
    pub fn pitch_salience(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("pitchSalience")?)
    }
}
