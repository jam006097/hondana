import { findKoboReader, koboReaderPage } from '../stores/kobo/reader.ts';
import { runReader } from './run.ts';

runReader(() => findKoboReader(koboReaderPage(), HONDANA_BOOK_ID));
