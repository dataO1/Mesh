/// This algorithm computes the centroid of an array. The centroid is normalized to
/// a specified range. This algorithm can be used to compute spectral centroid or
/// temporal centroid.
///
/// The spectral centroid is a measure that indicates where the "center of mass" of
/// the spectrum is. Perceptually, it has a robust connection with the impression of
/// "brightness" of a sound, and therefore is used to characterise musical timbre.
/// It is calculated as the weighted mean of the frequencies present in the signal,
/// with their magnitudes as the weights.
///
/// The temporal centroid is the point in time in a signal that is a temporal
/// balancing point of the sound event energy. It can be computed from the envelope
/// of the signal across audio samples [3] (see Envelope algorithm) or over the RMS
/// level of signal across frames [4] (see RMS algorithm).
///
/// Note:
/// - For a spectral centroid [hz], frequency range should be equal to samplerate/2
/// - For a temporal envelope centroid [s], range should be equal to
/// (audio_size_in_samples-1) / samplerate
/// - Exceptions are thrown when input array contains less than 2 elements.
///
/// References:
///   [1] Function Centroid -- from Wolfram MathWorld,
///   http://mathworld.wolfram.com/FunctionCentroid.html
///   [2] Spectral centroid - Wikipedia, the free encyclopedia,
///   https://en.wikipedia.org/wiki/Spectral_centroid
///   [3] G. Peeters, "A large set of audio features for sound description
///   (similarity and classification) in the CUIDADO project," CUIDADO I.S.T.
///   Project Report, 2004.
///   [4] Klapuri, A., & Davy, M. (Eds.). (2007). Signal processing methods for
///   music transcription. Springer Science & Business Media.
#[allow(dead_code)]
pub struct Centroid<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> Centroid<'a, crate::Initialized> {
    /// Sets the `range` parameter.
    ///
    /// the range of the input array, used for normalizing the results
    pub fn range(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("range", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<Centroid<'a, crate::Configured>, crate::algorithm::ConfigurationError> {
        Ok(Centroid {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> Centroid<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `array`: the input array
    pub fn compute(
        &mut self,
        array: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<CentroidResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("array", array)?;
        Ok(CentroidResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for Centroid<'a, crate::Initialized> {
    type Output = Centroid<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("Centroid")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct CentroidResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> CentroidResult<'algorithm, 'result> {
    /// Get the `centroid` output from the computation result.
    ///
    /// # Description
    ///
    /// the centroid of the array
    pub fn centroid(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("centroid")?)
    }
}
