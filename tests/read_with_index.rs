extern crate shapefile;

mod testfiles;

use shapefile::{dbase::FieldValue, Point, Polyline};
use std::io::Cursor;

#[test]
fn test_line_read_nth() {
    let mut reader = shapefile::ShapeReader::from_path(testfiles::LINE_PATH).unwrap();

    if let Some(shape) = reader.read_nth_shape(0) {
        let shp = shape.unwrap();
        testfiles::check_line_first_shape(&shp);
    } else {
        panic!("Should be Some(shape)")
    }

    assert!(reader.read_nth_shape(1).is_none());
}

#[test]
fn test_size_hint() {
    let mut reader = shapefile::ShapeReader::from_path(testfiles::LINE_PATH).unwrap();
    let mut iter = reader.iter_shapes();
    assert_eq!(iter.size_hint(), (1, Some(1)));
    iter.next();

    // size_hint must return the remaining length and not the entire length at the beginning.
    assert_eq!(iter.size_hint(), (0, Some(0)));
}

/// Polylines with 2, 3, ... points, each with its index as attribute.
fn reader_of_polylines() -> shapefile::Reader<Cursor<Vec<u8>>, Cursor<Vec<u8>>> {
    let (mut shp, mut shx) = (Cursor::new(Vec::new()), Cursor::new(Vec::new()));
    let mut dbf = Cursor::new(Vec::new());
    {
        let table = shapefile::dbase::TableWriterBuilder::new()
            .add_integer_field("index".try_into().unwrap())
            .build_with_dest(&mut dbf);
        let mut writer =
            shapefile::Writer::new(shapefile::ShapeWriter::with_shx(&mut shp, &mut shx), table);
        for i in 0..5 {
            let points = (0..i + 2).map(|x| Point::new(x as f64, 0.0)).collect();
            let mut record = shapefile::dbase::Record::default();
            record.insert("index".to_string(), FieldValue::Integer(i));
            writer
                .write_shape_and_record(&Polyline::new(points), &record)
                .unwrap();
        }
    }
    for cursor in [&mut shp, &mut shx, &mut dbf] {
        cursor.set_position(0);
    }
    shapefile::Reader::new(
        shapefile::ShapeReader::with_shx(shp, shx).unwrap(),
        shapefile::dbase::Reader::new(dbf).unwrap(),
    )
}

#[test]
fn test_iterate_after_seek_and_again() {
    fn indices(reader: &mut shapefile::Reader<Cursor<Vec<u8>>, Cursor<Vec<u8>>>) -> Vec<i32> {
        reader
            .iter_shapes_and_records_as::<Polyline, shapefile::dbase::Record>()
            .map(|result| {
                let (line, record) = result.unwrap();
                let index = line.total_point_count() as i32 - 2;
                assert_eq!(record.get("index"), Some(&FieldValue::Integer(index)));
                index
            })
            .collect()
    }

    let mut reader = reader_of_polylines();
    assert_eq!(indices(&mut reader), [0, 1, 2, 3, 4]);
    assert_eq!(indices(&mut reader), [0, 1, 2, 3, 4]);
    reader.seek(3).unwrap();
    assert_eq!(indices(&mut reader), [3, 4]);
    reader.seek(9).unwrap();
    assert_eq!(indices(&mut reader), []);
    reader.iter_shapes_and_records().next().unwrap().unwrap();
    assert_eq!(indices(&mut reader), [0, 1, 2, 3, 4]);
}
