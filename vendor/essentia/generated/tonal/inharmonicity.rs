/// This algorithm calculates the inharmonicity of a signal given its spectral
/// peaks. The inharmonicity value is computed as an energy weighted divergence
/// of the spectral components from their closest multiple of the fundamental
/// frequency. The fundamental frequency is taken as the first spectral peak from
/// the input. The inharmonicity value ranges from 0 (purely harmonic signal) to 1
/// (inharmonic signal).
///
/// Inharmonicity was designed to be fed by the output from the HarmonicPeaks
/// algorithm. Note that DC components should be removed from the signal before
/// obtaining its peaks. An exception is thrown if a peak is given at 0Hz.
///
/// An exception is thrown if frequency vector is not sorted in ascendently, if it
/// contains duplicates or if any input vector is empty.
///
/// References:
///   [1] G. Peeters, "A large set of audio features for sound description
///   (similarity and classification) in the CUIDADO project," CUIDADO I.S.T.
///   Project Report, 2004.
///
///   [2] Inharmonicity - Wikipedia, the free encyclopedia,
///   http://en.wikipedia.org/wiki/Inharmonicity
#[allow(dead_code)]
pub struct Inharmonicity<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> Inharmonicity<'a, crate::Initialized> {
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        Inharmonicity<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(Inharmonicity {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> Inharmonicity<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `frequencies`: the frequencies of the harmonic peaks [Hz] (in ascending order)
    /// * `magnitudes`: the magnitudes of the harmonic peaks (in frequency ascending
    /// order
    pub fn compute(
        &mut self,
        frequencies: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
        magnitudes: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<InharmonicityResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("frequencies", frequencies)?;
        self.algorithm.set_input("magnitudes", magnitudes)?;
        Ok(InharmonicityResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for Inharmonicity<'a, crate::Initialized> {
    type Output = Inharmonicity<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("Inharmonicity")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct InharmonicityResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> InharmonicityResult<'algorithm, 'result> {
    /// Get the `inharmonicity` output from the computation result.
    ///
    /// # Description
    ///
    /// the inharmonicity of the audio signal
    pub fn inharmonicity(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("inharmonicity")?)
    }
}
