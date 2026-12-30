/// This algorithm implements the rhythm transform. It computes a tempogram, a
/// representation of rhythmic periodicities in the input signal in the rhythm
/// domain, by using FFT similarly to computation of spectrum in the frequency
/// domain [1]. Additional features, including rhythmic centroid and a rhythmic
/// counterpart of MFCCs, can be derived from this rhythmic representation.
///
/// The algorithm relies on a time sequence of frames of Mel bands energies as an
/// input (see MelBands), but other types of frequency bands can be used as well
/// (see BarkBands, ERBBands, FrequencyBands). For each band, the derivative of
/// the frame to frame energy evolution is computed, and the periodicity of the
/// resulting signal is computed: the signal is cut into frames of "frameSize"
/// size and is analyzed with FFT. For each frame, the obtained power spectrums are
/// summed across all bands forming a frame of rhythm transform values.
///
/// Quality: experimental (non-reliable, poor accuracy according to tests on simple
/// loops, more tests are necessary)
///
/// References:
///   [1] E. Guaus and P. Herrera, "The rhythm transform: towards a generic
///   rhythm description," in International Computer Music Conference (ICMC’05),
///   2005.
#[allow(dead_code)]
pub struct RhythmTransform<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> RhythmTransform<'a, crate::Initialized> {
    /// Sets the `frameSize` parameter.
    ///
    /// the frame size to compute the rhythm trasform
    pub fn frame_size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("frameSize", value)?;
        Ok(self)
    }
    /// Sets the `hopSize` parameter.
    ///
    /// the hop size to compute the rhythm transform
    pub fn hop_size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("hopSize", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        RhythmTransform<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(RhythmTransform {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> RhythmTransform<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `mel_bands`: the energies in the mel bands
    pub fn compute(
        &mut self,
        mel_bands: impl crate::data::TryIntoDataContainer<
            crate::phantom::VectorVectorFloat,
        >,
    ) -> Result<RhythmTransformResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("mel_bands", mel_bands)?;
        Ok(RhythmTransformResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for RhythmTransform<'a, crate::Initialized> {
    type Output = RhythmTransform<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("RhythmTransform")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct RhythmTransformResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> RhythmTransformResult<'algorithm, 'result> {
    /// Get the `rhythm` output from the computation result.
    ///
    /// # Description
    ///
    /// consecutive frames in the rhythm domain
    pub fn rhythm(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorVectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("rhythm")?)
    }
}
